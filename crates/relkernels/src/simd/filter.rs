//! Whole-word comparisons of i32 values with a scalar, and of two
//! columns, written once over the primitives of [`Vectors`].

use super::{Simd, Vectors};
use crate::int32::Side;
use crate::ops::CompareOp;

/// Rows of a dense block whose value satisfies `value op scalar`, as bits in
/// row order. NULL rows compare like any other and are masked by the caller.
#[inline]
pub fn filter_dense(simd: Simd, values: &[i32; 64], scalar: i32, op: CompareOp) -> u64 {
    // SAFETY: the token proves that this processor runs the vector set of
    // the target, which `dense` is compiled for.
    unsafe { dense(simd, values, scalar, op) }
}

/// Rows of a block of slots whose i32 value satisfies `value op scalar` and
/// whose flag is not NULL, as bits in row order.
#[inline]
pub fn filter_slots(
    simd: Simd,
    values: &[u64; 64],
    nulls: &[bool; 64],
    scalar: i32,
    op: CompareOp,
) -> u64 {
    // SAFETY: as in filter_dense.
    unsafe { slots(simd, values, nulls, scalar, op) }
}

/// The lanes where `left op right` over two whole-word sides of columns:
/// dense or in slots, the two in any combination.
#[inline]
pub fn compare_sides(simd: Simd, left: Side<'_>, right: Side<'_>, op: CompareOp) -> u64 {
    // SAFETY: as in filter_dense, for `sides`.
    unsafe { sides(simd, left, right, op) }
}

// The functions compiled for the vector set of the target, into which the
// kernels below are inlined. Each is `unsafe` to call, whether or not the
// target has a set: where none runs it carries no feature, and its token
// has no values.

#[cfg_attr(
    all(target_arch = "aarch64", not(miri)),
    target_feature(enable = "neon")
)]
#[cfg_attr(
    all(target_arch = "x86_64", not(miri)),
    target_feature(enable = "avx2")
)]
unsafe fn dense(simd: Simd, values: &[i32; 64], scalar: i32, op: CompareOp) -> u64 {
    dense_word(simd, values, scalar, op)
}

#[cfg_attr(
    all(target_arch = "aarch64", not(miri)),
    target_feature(enable = "neon")
)]
#[cfg_attr(
    all(target_arch = "x86_64", not(miri)),
    target_feature(enable = "avx2")
)]
unsafe fn slots(
    simd: Simd,
    values: &[u64; 64],
    nulls: &[bool; 64],
    scalar: i32,
    op: CompareOp,
) -> u64 {
    slots_word(simd, values, nulls, scalar, op)
}

#[cfg_attr(
    all(target_arch = "aarch64", not(miri)),
    target_feature(enable = "neon")
)]
#[cfg_attr(
    all(target_arch = "x86_64", not(miri)),
    target_feature(enable = "avx2")
)]
unsafe fn sides(simd: Simd, left: Side<'_>, right: Side<'_>, op: CompareOp) -> u64 {
    sides_word(simd, left, right, op)
}

#[inline(always)]
fn dense_word<V: Vectors>(v: V, values: &[i32; 64], scalar: i32, op: CompareOp) -> u64 {
    // SAFETY: `pack` asks for the groups of a word only.
    pack(v, op, scalar, |group| unsafe { v.load(values, group) })
}

#[inline(always)]
fn slots_word<V: Vectors>(
    v: V,
    values: &[u64; 64],
    nulls: &[bool; 64],
    scalar: i32,
    op: CompareOp,
) -> u64 {
    // SAFETY: as in dense_word.
    pack(v, op, scalar, |group| unsafe {
        v.load_slots(values, group)
    }) & v.non_null_bits(nulls)
}

#[inline(always)]
fn sides_word<V: Vectors>(v: V, left: Side<'_>, right: Side<'_>, op: CompareOp) -> u64 {
    // One instance per storage pair, so that the loaders fold into the loop.
    match (left, right) {
        (Side::Dense(_), Side::Dense(_))
        | (Side::Dense(_), Side::Slots(_))
        | (Side::Slots(_), Side::Dense(_))
        | (Side::Slots(_), Side::Slots(_)) => {
            pack_pairs(v, op, side_loader(v, left), side_loader(v, right))
        }
        _ => unreachable!("a scalar side"),
    }
}

/// A loader of the lanes of a group of a column side.
#[inline(always)]
fn side_loader<V: Vectors>(v: V, side: Side<'_>) -> impl Fn(usize) -> V::I32 + '_ {
    move |group| match side {
        // SAFETY: `pack` asks for the groups of a word only, which lie
        // within the 64 rows of the side.
        Side::Dense(values) => unsafe { v.load(values, group) },
        // SAFETY: as above, for the loader of slots.
        Side::Slots(values) => unsafe { v.load_slots(values, group) },
        Side::Scalar(_) => unreachable!("a scalar side"),
    }
}

#[inline(always)]
fn pack_pairs<V: Vectors>(
    v: V,
    op: CompareOp,
    left: impl Fn(usize) -> V::I32,
    right: impl Fn(usize) -> V::I32,
) -> u64 {
    match op {
        CompareOp::Eq => v.pack(|g| v.eq(left(g), right(g))),
        CompareOp::Ne => v.pack(|g| v.not(v.eq(left(g), right(g)))),
        CompareOp::Lt => v.pack(|g| v.lt(left(g), right(g))),
        CompareOp::Le => v.pack(|g| v.le(left(g), right(g))),
        CompareOp::Gt => v.pack(|g| v.gt(left(g), right(g))),
        CompareOp::Ge => v.pack(|g| v.ge(left(g), right(g))),
    }
}

/// Compare the groups of a word with a scalar and pack the results into
/// 64 bits, with the comparison chosen once per word.
#[inline(always)]
fn pack<V: Vectors>(v: V, op: CompareOp, scalar: i32, load: impl Fn(usize) -> V::I32) -> u64 {
    let scalar = v.splat(scalar);
    match op {
        CompareOp::Eq => pack_with(v, load, |x| v.eq(x, scalar)),
        CompareOp::Ne => pack_with(v, load, |x| v.not(v.eq(x, scalar))),
        CompareOp::Lt => pack_with(v, load, |x| v.lt(x, scalar)),
        CompareOp::Le => pack_with(v, load, |x| v.le(x, scalar)),
        CompareOp::Gt => pack_with(v, load, |x| v.gt(x, scalar)),
        CompareOp::Ge => pack_with(v, load, |x| v.ge(x, scalar)),
    }
}

/// The bits of the 64 rows where `compare` holds of the loaded lanes.
#[inline(always)]
fn pack_with<V: Vectors>(
    v: V,
    load: impl Fn(usize) -> V::I32,
    compare: impl Fn(V::I32) -> V::M32,
) -> u64 {
    v.pack(|group| compare(load(group)))
}

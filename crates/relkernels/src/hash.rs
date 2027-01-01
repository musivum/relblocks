//! What the key hashes of [`int32::hash`](crate::int32::hash) and of
//! [`int64::hash`](crate::int64::hash) share: what a NULL key does, the
//! hash of 32 bits, and how the hash of a further key joins the ones
//! before it. A caller that hashes a key by itself meets the hashes of a
//! batch with these.

/// What a NULL key hashes as under [`NullKeys::Group`], before finalizing.
pub(crate) const NULL_KEY: u32 = 0x9e37_79b9;

/// What a NULL key does to its row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NullKeys {
    /// The row leaves the valid mask: a NULL key matches nothing in a join.
    Reject,
    /// The row stays and NULL hashes as the key -1640531527, from which the
    /// caller tells it: NULLs form one group.
    Group,
}

/// The 32-bit finalizer of MurmurHash3, its author's `fmix32`, which is
/// PostgreSQL's `murmurhash32`: a bijection on `u32` with full avalanche.
/// It is the last step of that hash and not the hash of 4 bytes.
#[inline]
pub fn fmix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

/// Fold the hash `b` of a further key into `a`: `a ^ (b + 0x9e3779b9 +
/// (a << 6) + (a >> 2))`, wrapping, PostgreSQL's `hash_combine`; invertible
/// in `b` for a fixed `a`.
#[inline]
pub fn hash_combine(a: u32, b: u32) -> u32 {
    a ^ b
        .wrapping_add(0x9e37_79b9)
        .wrapping_add(a << 6)
        .wrapping_add(a >> 2)
}

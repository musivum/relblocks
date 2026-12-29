//! The passes in pieces against models written apart from the code: the
//! clearing of a key and the regrowth, stopped after every piece and
//! resumed from their cursors' words, over tables whose chunks hold more
//! records than a piece takes, and none; their counts of pieces against
//! the most; each pass in one call against its pieces; and cursors of any
//! value over the world's tables.

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use super::world::{Guarded, World, cases, quiet};
use super::*;
use crate::table::testing::{Column, Keys};

/// Records of a chunk of the tests: more than a piece takes, so that a
/// chunk is walked in two pieces.
const CHUNK_RECORDS: usize = PASS_RECORDS + PASS_RECORDS / 2;

/// The configuration of the tests' tables: one key and a payload.
const CONFIG: TableConfig = TableConfig {
    nkeys: 1,
    payload_size: 8,
};

/// The counts of records of the tests' tables: none, one, at the edges of
/// a piece and of a chunk, and over three chunks; a few under Miri.
fn sizes() -> Vec<usize> {
    if cfg!(miri) {
        vec![0, 1, 5]
    } else {
        vec![
            0,
            1,
            PASS_RECORDS - 1,
            PASS_RECORDS,
            PASS_RECORDS + 1,
            CHUNK_RECORDS,
            2 * CHUNK_RECORDS + PASS_RECORDS + 7,
        ]
    }
}

/// The key of row `row`: values that repeat, so that a key has several
/// records.
fn key_of(row: usize) -> i32 {
    (row * 7 % 61) as i32
}

/// A table of `nrows` rows of [`key_of`], over chunks of
/// [`CHUNK_RECORDS`] records, and an empty chunk after them when `empty`.
fn table_of(nrows: usize, empty: bool) -> Result<OwnedTable> {
    let record = record_bytes(&CONFIG)?;
    let mut table = OwnedTable::new(&CONFIG, nrows as u64, CHUNK_HEADER + CHUNK_RECORDS * record)?;
    let keys: Vec<i32> = (0..nrows).map(key_of).collect();
    let hashes: Vec<u32> = keys.iter().map(|&key| hash_i32(key)).collect();
    let columns = [Column::new(&keys, None)];
    insert_all(
        &mut table,
        &hashes,
        &Keys(&columns),
        Some(&payload_for(nrows)),
    )?;
    if empty {
        table.add_chunk()?;
    }
    Ok(table)
}

/// The words of every chunk.
fn chunk_words(table: &mut OwnedTable) -> Vec<Vec<u64>> {
    (0..table.chunks())
        .map(|chunk| table.chunk_words(chunk).to_vec())
        .collect()
}

/// The words of every chunk with each record's word at `byte` of the
/// record changed by `change`: a model of what a pass writes.
fn each_record(chunks: &[Vec<u64>], byte: usize, change: impl Fn(u64) -> u64) -> Vec<Vec<u64>> {
    let record = record_bytes(&CONFIG).unwrap();
    chunks
        .iter()
        .map(|words| {
            let mut words = words.clone();
            let used = words[0] as usize;
            for at in (CHUNK_HEADER..used).step_by(record) {
                let word = (at + byte) / 8;
                words[word] = change(words[word]);
            }
            words
        })
        .collect()
}

/// The records of every key a probe and its next matches find, or, with
/// `grouped`, its steps to the record right after when that one has the
/// same keys: so the records of a key are all found only when they lie
/// next to each other in their chain.
fn records_by_key(table: &Table<'_>, nrows: usize, grouped: bool) -> Result<BTreeMap<i32, usize>> {
    let mut found = BTreeMap::new();
    for key in (0..nrows).map(key_of) {
        if found.contains_key(&key) {
            continue;
        }
        let (mut rows, mut refs) = ([1], [0]);
        let mut matches = Matches::new(&mut rows, &mut refs)?;
        let probe_keys = [Column::new(&[key], None)];
        let mut left = table.probe(&[hash_i32(key)], &Keys(&probe_keys), &mut matches)?;
        let mut count = 0;
        while left > 0 {
            count += 1;
            left = if grouped {
                table.next_in_group(&mut matches)?
            } else {
                table.next_match(&mut matches)?
            };
        }
        found.insert(key, count);
    }
    Ok(found)
}

/// The cleared key in pieces, one a call from the cursor's words: the key
/// of every record is 0, every other byte as it was, the count is the
/// records', and the pieces stay within the most, more than one for a
/// chunk that holds more records than a piece.
#[test]
fn a_key_cleared_in_pieces_is_the_model() -> Result<()> {
    for nrows in sizes() {
        for empty in [false, true] {
            let mut table = table_of(nrows, empty)?;
            let chunks = table.chunks();
            let expected = each_record(&chunk_words(&mut table), RECORD_HEADER, |_| 0);
            let (mut raw, mut pieces) = ([0; 2], 0);
            let count = loop {
                let mut pass = Pass::from_raw(raw);
                let done = quiet(|| table.table_mut()?.clear_key_piece(0, &mut pass))?;
                raw = pass.raw();
                pieces += 1;
                if let Some(count) = done {
                    break count;
                }
            };
            ensure!(count == nrows as u64, "{nrows} rows: the count {count}");
            ensure!(
                chunk_words(&mut table) == expected,
                "{nrows} rows: the chunks"
            );
            // The check, then a piece for each started piece of records of
            // each chunk, an empty one too.
            let mut records = 0;
            for chunk in 0..chunks {
                let held =
                    (table.chunk_words(chunk)[0] as usize - CHUNK_HEADER) / record_bytes(&CONFIG)?;
                records += held.div_ceil(PASS_RECORDS).max(1);
            }
            let want = 1 + records.max(1) as u64;
            ensure!(pieces == want, "{nrows} rows: {pieces} pieces, not {want}");
            ensure!(pieces <= Pass::most_pieces(chunks), "past the most");
        }
    }
    Ok(())
}

/// The regrowth in pieces, one a call from the cursor's words: every key
/// finds its records through the new index, next to each other in their
/// chain, the count is the records', every byte of the chunks but the next
/// fields is as it was, and the pieces stay within the most.
#[test]
fn a_regrowth_in_pieces_is_the_model() -> Result<()> {
    for nrows in sizes() {
        for empty in [false, true] {
            let mut table = table_of(nrows, empty)?;
            let chunks = table.chunks();
            // The word of a record's hash and next field, the next cleared.
            let unlinked =
                |word: u64| word & u64::from_ne_bytes([0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0]);
            let expected = each_record(&chunk_words(&mut table), RECORD_NEXT_OFFSET, unlinked);
            let model: BTreeMap<i32, usize> = (0..nrows).fold(BTreeMap::new(), |mut model, row| {
                *model.entry(key_of(row)).or_default() += 1;
                model
            });
            let capacity = 4 * nrows as u64 + 8;
            let len = index_size(&CONFIG, capacity)?;
            let mut index = vec![0_u64; len / 8];
            let (mut raw, mut pieces) = ([0; 2], 0);
            loop {
                let mut pass = Pass::from_raw(raw);
                let mut handle = table.table_mut()?;
                // SAFETY: the new index is ours alone, the same each piece.
                let done = quiet(|| unsafe {
                    handle.regrow_piece(index.as_mut_ptr().cast(), len, capacity, &mut pass)
                })?;
                raw = pass.raw();
                pieces += 1;
                if done {
                    ensure!(handle.stats().records == nrows as u64, "the count");
                    ensure!(handle.stats().region_len == len as u64, "the index");
                    let found = records_by_key(&handle, nrows, false)?;
                    ensure!(found == model, "{nrows} rows: the keys' records");
                    let grouped = records_by_key(&handle, nrows, true)?;
                    ensure!(grouped == model, "{nrows} rows: the groups");
                    break;
                }
            }
            let next_cleared = each_record(&chunk_words(&mut table), RECORD_NEXT_OFFSET, unlinked);
            ensure!(next_cleared == expected, "{nrows} rows: the chunks");
            ensure!(pieces <= Pass::most_pieces(chunks), "past the most");
        }
    }
    Ok(())
}

/// The filter of `nrows` rows of [`key_of`] that adds every row's hash
/// at once: the model of a filter filled from the table's records.
fn filter_of(nrows: usize) -> Result<Vec<u64>> {
    let hashes: Vec<u32> = (0..nrows).map(|row| hash_i32(key_of(row))).collect();
    let mut words = vec![0; bloom::words_for(nrows as u64)?];
    let rows = all_rows(nrows);
    bloom::add(&mut words, &hashes, &RowMaskView::try_new(nrows, &rows)?)?;
    Ok(words)
}

/// A join's filter filled in pieces, one a call from the cursor's words,
/// over words that held anything: the filter of every row's hash added at
/// once, within the most pieces.
#[test]
fn a_filter_filled_in_pieces_is_the_model() -> Result<()> {
    for nrows in sizes() {
        for empty in [false, true] {
            let table = table_of(nrows, empty)?;
            let model = filter_of(nrows)?;
            let mut words = vec![u64::MAX; model.len()];
            let (mut raw, mut pieces) = ([0; 2], 0);
            loop {
                let mut pass = Pass::from_raw(raw);
                let done = quiet(|| table.table()?.bloom_piece(&mut words, &mut pass))?;
                raw = pass.raw();
                pieces += 1;
                if done {
                    break;
                }
            }
            ensure!(words == model, "{nrows} rows: the filter");
            ensure!(pieces <= Pass::most_pieces(table.chunks()), "past the most");
        }
    }
    Ok(())
}

/// A shared filter built in pieces, one a call from the cursor's words:
/// it is not ready until the last piece, then it is the filter of every
/// row's hash added at once; a second participant that comes after the
/// claim ends its pass having built nothing.
#[test]
fn a_shared_filter_built_in_pieces_is_the_model() -> Result<()> {
    for nrows in sizes() {
        for empty in [false, true] {
            let table = table_of(nrows, empty)?;
            let model = filter_of(nrows)?;
            let mut shared = vec![u64::MAX; 1 + model.len()];
            {
                let filter = bloom::SharedFilter::from_mut(&mut shared)?;
                filter.init();
                let (mut raw, mut pieces, mut other) = ([0; 2], 0, None);
                let built = loop {
                    let mut pass = Pass::from_raw(raw);
                    let built = quiet(|| table.table()?.try_build_bloom_piece(&filter, &mut pass))?;
                    raw = pass.raw();
                    pieces += 1;
                    if let Some(built) = built {
                        break built;
                    }
                    ensure!(!filter.ready(), "{nrows} rows: ready before the last piece");
                    // Past the claim, the second piece of a table of at
                    // most PASS_CHUNKS chunks, a second participant's pass.
                    if pieces == 2 {
                        let mut late = Pass::start();
                        other = loop {
                            let piece = table.table()?.try_build_bloom_piece(&filter, &mut late)?;
                            if piece.is_some() {
                                break piece;
                            }
                        };
                    }
                };
                ensure!(built && filter.ready(), "{nrows} rows: not built");
                ensure!(pieces <= Pass::most_pieces(table.chunks()), "past the most");
                ensure!(other == Some(false), "{nrows} rows: the second built");
            }
            ensure!(shared[1..] == model[..], "{nrows} rows: the filter");
        }
    }
    Ok(())
}

/// Every word of a table: its index's and its chunks'.
fn table_words(table: &mut OwnedTable) -> (Vec<u64>, Vec<Vec<u64>>) {
    (table.index_words().to_vec(), chunk_words(table))
}

/// Run `piece` over a cursor made of its words again before every piece,
/// until it gives the pass's result.
fn in_pieces<T>(mut piece: impl FnMut(&mut Pass) -> Result<Option<T>>) -> Result<T> {
    let mut raw = Pass::start().raw();
    loop {
        let mut pass = Pass::from_raw(raw);
        if let Some(result) = piece(&mut pass)? {
            return Ok(result);
        }
        raw = pass.raw();
    }
}

/// Each of the four passes in one call and in pieces, over equal tables
/// and, for a shared build, equal filters, not claimed and claimed by
/// another participant: the same result, chunks, index and filter. A
/// cleared key leaves the index as it was, and a filter the whole table.
#[test]
fn a_pass_in_one_call_is_its_pieces() -> Result<()> {
    for nrows in sizes() {
        for empty in [false, true] {
            let what = format!("{nrows} rows, an empty chunk: {empty}");
            let (mut whole, mut pieces) = (table_of(nrows, empty)?, table_of(nrows, empty)?);
            let before = table_words(&mut whole);
            ensure!(table_words(&mut pieces) == before, "{what}: unequal tables");

            let nwords = bloom::words_for(nrows as u64)?;
            let (mut one, mut other) = (vec![u64::MAX; nwords], vec![1; nwords]);
            whole.table()?.bloom(&mut one)?;
            in_pieces(|pass| {
                let done = pieces.table()?.bloom_piece(&mut other, pass)?;
                Ok(done.then_some(()))
            })?;
            ensure!(one == other, "{what}: the filters");

            for claimed in [false, true] {
                let mut filters = [vec![0; 1 + nwords], vec![0; 1 + nwords]];
                let mut built = [None; 2];
                for (at, words) in filters.iter_mut().enumerate() {
                    let filter = bloom::SharedFilter::from_mut(words)?;
                    filter.init();
                    ensure!(!claimed || bloom::FilterShared::claim(&filter));
                    built[at] = Some(if at == 0 {
                        whole.table()?.try_build_bloom(&filter)?
                    } else {
                        in_pieces(|pass| {
                            Ok(pieces.table()?.try_build_bloom_piece(&filter, pass)?)
                        })?
                    });
                }
                ensure!(built == [Some(!claimed); 2], "{what}: built {built:?}");
                ensure!(filters[0] == filters[1], "{what}: the shared filters");
            }
            ensure!(
                table_words(&mut whole) == before,
                "{what}: a filter's table"
            );
            ensure!(table_words(&mut pieces) == before, "{what}: and in pieces");

            let capacity = 4 * nrows as u64 + 8;
            let len = index_size(&CONFIG, capacity)?;
            let mut indexes = [vec![0_u64; len / 8], vec![0_u64; len / 8]];
            let [one, other] = &mut indexes;
            // Each table through one handle from here on: the regrowth moves
            // the handle to the new index, and its owner keeps the old one.
            let (mut whole_table, mut pieces_table) = (whole.table_mut()?, pieces.table_mut()?);
            // SAFETY: the new index is ours alone.
            unsafe { whole_table.regrow(one.as_mut_ptr().cast(), len, capacity) }?;
            in_pieces(|pass| {
                let index = other.as_mut_ptr().cast();
                // SAFETY: the new index is ours alone, the same each piece.
                let done = unsafe { pieces_table.regrow_piece(index, len, capacity, pass) }?;
                Ok(done.then_some(()))
            })?;
            let stats = whole_table.stats();
            ensure!(
                stats.region_len == len as u64,
                "{what}: still the old index"
            );
            ensure!(stats.records == nrows as u64, "{what}: the records");
            ensure!(pieces_table.stats() == stats, "{what}: the regrown tables");
            let found = records_by_key(&whole_table, nrows, true)?;
            ensure!(
                records_by_key(&pieces_table, nrows, true)? == found,
                "{what}: the groups"
            );

            let cleared = whole_table.clear_key(0)?;
            let count = in_pieces(|pass| Ok(pieces_table.clear_key_piece(0, pass)?))?;
            ensure!(
                cleared == count && count == nrows as u64,
                "{what}: the counts"
            );
            ensure!(
                whole_table.stats() == stats,
                "{what}: a cleared key's index"
            );
            ensure!(indexes[0] == indexes[1], "{what}: the new indexes");
            let after = table_words(&mut whole);
            ensure!(
                table_words(&mut pieces) == after,
                "{what}: the cleared tables"
            );
            ensure!(after.0 == before.0, "{what}: the old index");

            // The index of a cleared key, of equal tables whose own it is.
            let (mut whole, mut pieces) = (table_of(nrows, empty)?, table_of(nrows, empty)?);
            whole.table_mut()?.clear_key(0)?;
            in_pieces(|pass| Ok(pieces.table_mut()?.clear_key_piece(0, pass)?))?;
            let after = table_words(&mut whole);
            ensure!(table_words(&mut pieces) == after, "{what}: a key cleared");
            ensure!(after.0 == before.0, "{what}: the index of a cleared key");
        }
    }
    Ok(())
}

/// A cursor of any two words given to each of the four passes over a
/// world's table:
/// the pass fails with a wrong call, or ends within the most pieces;
/// no call takes memory or writes past a block. A regrowth's new index is
/// new, or has its header from the pass's own first pieces, its buckets
/// cleared or of any bytes, as an index an earlier pass left.
#[test]
fn a_cursor_of_any_value_ends_or_fails() {
    let words = (
        0..8_u64,
        any::<u64>(),
        0..6_usize,
        prop_oneof![Just(0), Just(CHUNK_HEADER), 0..512_usize],
    );
    let mut runner = TestRunner::new(Config {
        cases: if cfg!(miri) { 4 } else { 256 },
        ..Config::default()
    });
    let outcome = runner.run(
        &(cases(), words, 0..3_u8, any::<u8>()),
        |(case, (phase, count, chunk, byte), index, fill)| {
            let raw = [count << 8 | phase, (chunk as u64) << 32 | byte as u64];
            let world = World::build(&case);
            let chunks = world.lens.len();
            let most = Pass::most_pieces(chunks);
            let mut pass = Pass::from_raw(raw);
            let mut pieces = 0;
            let cleared = loop {
                let piece = quiet(|| world.table_mut()?.clear_key_piece(0, &mut pass));
                pieces += 1;
                match piece {
                    Ok(None) if pieces < most => {}
                    Ok(None) => break Err(None),
                    Ok(Some(_)) => break Ok(()),
                    Err(error) => break Err(Some(error)),
                }
            };
            prop_assert!(!matches!(cleared, Err(None)), "past the most pieces");
            if let Err(Some(error)) = cleared {
                prop_assert!(
                    error.kind() == Kind::WrongCall || error.kind() == Kind::Damaged,
                    "{error:?}"
                );
            }
            prop_assert!(world.guarded(), "a write past a block");

            let world = World::build(&case);
            let capacity = 2 * world.capacity;
            let grown = Guarded::new(index_size(&world.config, capacity).unwrap());
            if index > 0 {
                // The pieces of the check and of the new index, from the start.
                let mut start = Pass::start();
                for _ in 0..Pass::most_pieces(chunks) {
                    let piece = world.table_mut().and_then(|mut table| {
                        // SAFETY: the new index is ours alone.
                        unsafe { table.regrow_piece(grown.base(), grown.len, capacity, &mut start) }
                    });
                    if start.raw()[0] & 0xff == 2 || !matches!(piece, Ok(false)) {
                        break;
                    }
                }
                if index == 2 {
                    // SAFETY: the buckets past the header lie inside the block.
                    unsafe {
                        std::ptr::write_bytes(
                            grown.base().add(HEADER_SIZE),
                            fill,
                            grown.len - HEADER_SIZE,
                        );
                    }
                }
            }
            let mut pass = Pass::from_raw(raw);
            let mut pieces = 0;
            loop {
                let piece = quiet(|| {
                    world.table_mut().and_then(|mut table| {
                        // SAFETY: the new index is ours alone.
                        unsafe { table.regrow_piece(grown.base(), grown.len, capacity, &mut pass) }
                    })
                });
                pieces += 1;
                match piece {
                    Ok(false) => prop_assert!(pieces < most, "past the most pieces"),
                    Ok(true) | Err(_) => break,
                }
            }
            prop_assert!(world.guarded() && grown.guarded(), "a write past a block");

            let world = World::build(&case);
            let mut words = vec![0; bloom::words_for(64).unwrap()];
            let mut pass = Pass::from_raw(raw);
            let mut pieces = 0;
            loop {
                let piece = quiet(|| world.table()?.bloom_piece(&mut words, &mut pass));
                pieces += 1;
                match piece {
                    Ok(false) => prop_assert!(pieces < most, "past the most pieces"),
                    Ok(true) | Err(_) => break,
                }
            }

            let mut shared = vec![0; bloom::shared_words_for(64).unwrap()];
            let filter = bloom::SharedFilter::from_mut(&mut shared).unwrap();
            filter.init();
            let mut pass = Pass::from_raw(raw);
            let mut pieces = 0;
            loop {
                let piece = quiet(|| world.table()?.try_build_bloom_piece(&filter, &mut pass));
                pieces += 1;
                match piece {
                    Ok(None) => prop_assert!(pieces < most, "past the most pieces"),
                    Ok(Some(_)) | Err(_) => break,
                }
            }
            prop_assert!(world.guarded(), "a write past a block");
            Ok(())
        },
    );
    if let Err(failure) = outcome {
        panic!("{failure}");
    }
}

/// The most pieces of a pass over one chunk of the most bytes, full of
/// records of the least size, one key and no payload, bound the pieces of
/// the longest pass over it, a shared filter's, and are at most three
/// more: no looser than the pieces the count adds for the phases a pass
/// may not have.
#[test]
#[cfg_attr(miri, ignore = "inserts 43 thousand rows")]
fn the_most_pieces_bound_a_full_chunk_closely() -> Result<()> {
    let config = TableConfig {
        nkeys: 1,
        payload_size: 0,
    };
    let nrows = (MAX_CHUNK_LEN - CHUNK_HEADER) / record_bytes(&config)?;
    let mut table = OwnedTable::new(&config, nrows as u64, MAX_CHUNK_LEN)?;
    let keys: Vec<i32> = (0..nrows).map(key_of).collect();
    let hashes: Vec<u32> = keys.iter().map(|&key| hash_i32(key)).collect();
    let columns = [Column::new(&keys, None)];
    insert_all(&mut table, &hashes, &Keys(&columns), None)?;
    ensure!(table.chunks() == 1, "{} chunks", table.chunks());
    let mut shared = vec![0; bloom::shared_words_for(nrows as u64)?];
    let filter = bloom::SharedFilter::from_mut(&mut shared)?;
    filter.init();
    let mut pass = Pass::start();
    let mut pieces = 1;
    while table
        .table()?
        .try_build_bloom_piece(&filter, &mut pass)?
        .is_none()
    {
        pieces += 1;
    }
    let most = Pass::most_pieces(1);
    ensure!(
        pieces <= most && most <= pieces + 3,
        "{pieces} pieces, the most {most}"
    );
    Ok(())
}

/// The most pieces of a pass grow with its chunks and stop at the largest
/// count.
#[test]
fn the_most_pieces_of_a_pass() {
    assert!(Pass::most_pieces(0) >= 4);
    assert!(Pass::most_pieces(1) > Pass::most_pieces(0));
    assert!(Pass::most_pieces(MAX_CHUNKS) > Pass::most_pieces(MAX_CHUNKS - 1));
    assert_eq!(Pass::most_pieces(usize::MAX), u64::MAX);
    assert_eq!(Pass::from_raw([0; 2]), Pass::start());
    let raw = [0x1234_5678_9abc_de02, 3 << 32 | 64];
    assert_eq!(Pass::from_raw(raw).raw(), raw);
}

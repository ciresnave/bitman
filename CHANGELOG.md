# Changelog

All notable changes to this project will be documented in this file.

## [6.1.0] - 2026-12-23 (allocated by pm-assist; additive, not breaking)

### Added

- `BitMan::fixed_bit_width()` (default `None`): integers and `Bit` report their width, so a slice, array or `Vec` of them finds a bit by arithmetic instead of walking its elements.
- `From<Vec<Bit>> for Bits`.

### Changed

- `Field::read` and `Field::write` no longer build intermediate copies of the bits.

## [6.0.0] - 2026-12-21 (allocated by pm-assist; Breaking)

### Breaking

- `Bits::zero()` is now the single bit `0` and `Bits::one()` is the single bit `1`; adding either to a `Bits` keeps that `Bits`' width.

### Changed

- `Bits::from_be_bytes_of_le_bits` takes `&[u8]`, like the other `from_` constructors, and is `#[must_use]`.
- README: install line, operators, byte-layout method names, `Field` types.
- Tests on Windows and macOS in CI; benchmarks use criterion 0.8.2.

## [5.0.0] - 2026-12-20 (allocated by pm-assist; Breaking)

### Breaking

- `&=`, `|=` and `^=` on `Bits` now give the same result as `a = a & b`, `a = a | b` and `a = a ^ b`: the result has the length of the shorter operand.

## [4.0.0] - 2026-12-17

### Breaking

- `!Bits` now inverts every bit.
- `Bits >> n` (both `usize` and `u32`) now shifts toward the least significant end and fills the front with zeros.
- `Bits::is_one()` now means only the last bit is set, for any non-empty length.
- `Bits::one()` sets the last bit of its 192 bits.

### Changed

- `Bits << n` and `Bits >> n` with `n` at or above the length give all zeros of the same length.

### Added

- Tests for the `Bits` operators.

## [3.2.3]

- CI: the `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (no Docker Hub pull).

## [3.2.2]

### Changed

- Criterion benchmarks for BitMan, Field and Bits (dev-dependency criterion 0.7.0); flamegraph how-to; ROADMAP numbers. No library code change.

## [3.2.1]

### Documentation

- Field re-sweep added to `docs/PATENT-SWEEP.md`; ROADMAP updated.

### CI

- Report-only `llvm-cov` coverage job (Linux).

## [3.2.0]

### Added

- `Field { offset, len }`: define a run of bits once, then `read::<T, _>(&value)` / `write(&mut value, v)` on any `BitMan` value (integers, `Bits`, arrays, slices, `Vec`s). Offsets count from the most significant bit; reads right-align; writes keep the low `len` bits and leave other bits untouched.

## [3.1.3]

### Documentation

- ROADMAP: PropTest marked done; owners named for the coverage and profiling rows.

## [3.1.2]

### Documentation

- Patent sweep refreshed for 3.1.0 (new `BitMan` capability) and the two previously unread hits read.

## [3.1.1]

### Documentation

- ROADMAP: record #1 as done and the remaining backlog item (typed fields).

## [3.1.0]

### Added

- `BitMan` is now public: `bit_len`, `bit`, `set_bit`, `bits`, `set_bits` (bit 0 is the most significant bit; indices are `usize`; out of range panics). Implemented for all primitive integers, `Bit`, `Bits`, and for `[T; N]`, `[T]` and `Vec<T>` where `T: BitMan` (one long bit sequence). Closes the arrays/vectors request in #1.

## [3.0.3]

### Documentation

- README rewritten to describe the API that exists (the old text documented `to_bits`, `AnyIntegerType`, `as_integer`, none of which exist); its examples are compiled as doctests via the crate docs.
- Removed the README roadmap section describing multithreading code that is not in the crate.

## [3.0.2]

Use 3.0.2 or later: 3.0.0 and 3.0.1 return wrong results from the integer and byte conversions below.
Bits index 0 is the most significant bit.

### Fixed

- `Bits::from(u8)` (before -> after): `Bits::from(0b1000_0001u8)` had 1 bit, now 8 (`10000001`). The width was counted in bytes, so `u16/u32/u64/u128` gave 2/4/8/16 bits, now 16/32/64/128.
- `u8::from(&Bits)` and the other integer conversions: `10000001` read as 128, now 129; 3 bits `101` now read as 5 (right-aligned; the old shift was counted in bytes); more bits than the type holds now keep the low-order bits.
- `Bits::to_be_bytes`: `10000001` gave `[128]`, now `[129]`; a partial first byte is now padded with leading zero bits. `to_le_bytes`, `to_be_bytes_of_le_bits` and `to_le_bytes_of_le_bits` follow (the last two reverse the bit order within each byte).
- `Bits::from_be_bytes_of_le_bits` always returned an empty `Bits`; `from_le_bytes_of_le_bits` therefore did too. Both now round-trip with their `to_` counterparts.
- `Bits + Bits` returned an empty `Bits` for any input (the loop range was empty), now binary addition at the wider width, dropping a carry out of the top (`200u8 + 100u8` as `Bits` is 44).
- The internal `set_bits` wrote inverted bits at the wrong offset; fixed (it is not public yet).

## [3.0.1]

### Miscellaneous

- Added .github/CODEOWNERS

## [unreleased]

### Bug Fixes

- Repaired corrupted README.md
- Updated dependency versions

### Documentation

- Minor update to README.md
- Update README.md
- Updated README.md to sound less anti-Rust
- Corrected minor documentation issues
- Added note to README.md about automated git cliff
- Added note about post-commit hook to README.md
- Added iterable info to README.md
- Changed catch phrase in README.md

### Miscellaneous Tasks

- Removed git-cliff as a dev dependency

### Refactor

- Split bitman into multiple files
- Fixed several minor clippy complaints
- Added #[inline] to function calls
- Changed references from structs to Self where possible.

<!-- generated by git-cliff -->

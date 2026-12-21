# README trial checklist

A fresh agent, with no access to this repository, follows only the published README. About ten minutes.

1. Take the README from the published `.crate` (`static.crates.io/crates/bitman/bitman-<version>.crate`), not from the repository.
2. New empty project outside any repository: `cargo new trial && cd trial && cargo add bitman`.
3. Paste every README snippet as an assert, one at a time; each must compile unchanged (merge imports only) and pass.
4. Methods named in prose must exist under exactly that name: `to_be_bytes`, `to_le_bytes`, `to_be_bytes_of_le_bits`, `to_le_bytes_of_le_bits` and the `from_` forms.
5. Operators: `&`, `|`, `^`, `!`, `<<`, `>>`, `+`, `&=`, `|=`, `^=`; operands of different lengths give the shorter length; `Bits::zero()` and `Bits::one()` are one bit wide.
6. `BitMan` on `u16`, a signed integer, `[u8; N]`, `&mut [u8]` and `Vec<u8>`; out-of-range `set_bit` panics.
7. `Field` read and write across a byte boundary; a field that does not fit panics.
8. Report: what compiled, what the README promises that is false or unnamed, links that do not resolve on crates.io and docs.rs.

Last runs (results, on the published text):

- 4.0.0, 2026-12-17: every README snippet compiled and passed.
- 5.0.0, 2026-12-20: all 7 snippets passed; the four byte-layout method names exist; `BitMan` worked on `u16`, `i16`, `[u8; N]`, `&mut [u8]` and `Vec<u8>`; out-of-range `set_bit` and `bit` panic; a `Field` that does not fit panics on read and write; `&`, `|`, `^`, `&=`, `|=`, `^=` give the shorter length.

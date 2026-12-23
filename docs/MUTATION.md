# Mutation testing

`cargo mutants` changes the code one small way at a time and runs the tests; a change the tests do
not notice (a *survivor*) names a behaviour nothing checks. Each survivor is killed by a test or
listed below with why it cannot or need not be.

## Run it

```
CARGO_TARGET_DIR=C:/cb/bitman-mut python C:/Projects/tools/build-slot.py --big -- \
    cargo mutants --timeout-multiplier 3 --minimum-test-timeout 60 -j1 --output <dir>
```

Needs `cargo install cargo-mutants` (27.1.0 was used). Survivors are in `<dir>/mutants.out/missed.txt`.

## Run 1, 2026-12-19, commit 82e5cb7: 204 mutants, 185 caught, 7 missed, 4 timeouts, 8 unviable

Jobs 1 (`-j1`), own target directory `C:/cb/bitman-mut`, nothing else building in that directory.
31 minutes.

Killed by a new test (`tests/bits_misc.rs`):

| Survivor | Test |
|---|---|
| `src/bit.rs:34` `Display for Bit::fmt` returning `Ok(Default::default())` | `a_single_bit_displays_its_value` |
| `src/bits.rs:331` `checked_shl`, `>` to `>=` | `checked_shl_by_exactly_the_length_gives_all_zeros` |
| `src/bits.rs:398` `BitMan for Bits::bits` returning `Default::default()` | `bits_of_a_bits_is_a_copy` |

Justified, not killed (equivalent mutants):

| Survivor | Why |
|---|---|
| `src/bit.rs:208` `Bit::zero` to `Default::default()` | `Bit::default()` is `Bit(false)`, the same value. |
| `src/bits.rs:80` `pack_bytes`, `\|` to `^` | Each bit goes to its own position, so the operands share no set bit and `\|` equals `^`. |
| `src/bits.rs:482:36` `Add`, `\|` to `^` in the carry | `(left & right)` and `(carry & (left ^ right))` are never both true, so `\|` equals `^`. |
| `src/bits.rs:482:53` `Add`, `^` to `\|` in the carry | The two differ only when `left`, `right` and `carry` are all true, where `left & right` already makes the carry true. |
| 4 timeouts: `+=` to `*=` on the loop counter in `Display for Bits::fmt` (`:150`), `BitAnd` (`:166`), `BitOr` (`:195`), `BitXor` (`:224`) | The counter stays 0, so the loop never ends and the tests hang, which is how the run counts them. |

Proofs for the `Add` carry rows (left = l, right = r, carry = c; the carry is `(l & r) | (c & (l ^ r))`):
`l & r` true means `l ^ r` false, so the two sides of the `|` are never both true and `|` equals `^`;
and `c & (l | r)` differs from `c & (l ^ r)` only at l = r = 1, where `l & r` is already true.
For `pack_bytes`, the fold starts at 0 and each position sets a distinct bit, so `byte | x` equals `byte ^ x`.
For `Bit::zero`, `Bit` derives `Default` as `Bit(false)`.

## Rerun, 2026-12-20, commit 7339c29: the three killed functions

`-F "checked_shl|BitMan for Bits>::bits|Display for Bit>::fmt"`, jobs 1, target directory `C:/cb/bitman-mut`,
output `C:/cb/bitman-mut-out2`. The ten tests in `tests/bits_misc.rs` pass first. Result: 11 mutants,
10 caught, 0 missed, 0 timeouts, 1 unviable, 2 minutes.

## Run 2, 2026-12-21, commit b5027b9: the fixed-width lookup and `Field`

Filter `-F 'locate|fixed_bit_width|BitMan for \[T\]::bit_len|Field::read|Field::write'`, listed first (30 mutants, so the filter selects code), jobs 1 (`-j1`), target directory `C:/cb/bitman-mut`, output `C:/cb/bitman-mut-out3`, large-test slot. Result: 30 mutants, 29 caught, 0 missed, 0 timeouts, 1 unviable, 8 minutes.

The arithmetic lookup in `locate` (`index / width`, `index % width`, the bounds assert) and the fixed-width `bit_len` are covered by the property test `arithmetic_lookup_agrees_with_walking` in `tests/bitman_trait.rs`; the mutants that change those operators are among the 29 caught.


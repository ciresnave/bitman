//! `Bits` construction, indexing, iteration, `Mul`, `One` and the borrowed shift.
use bitman::{Bit, Bits};
use num_traits::{One, Zero};

fn bits(pattern: &str) -> Bits {
    Bits::new(&pattern.chars().map(|c| Bit(c == '1')).collect::<Vec<_>>())
}

fn text(b: &Bits) -> String {
    b.iter().map(|x| if x.0 { '1' } else { '0' }).collect()
}

#[test]
fn new_copies_the_given_bits_in_order() {
    let b = bits("1011");
    assert_eq!(b.len(), 4);
    assert_eq!(text(&b), "1011");
    assert_eq!(Bits::new(&[]).len(), 0);
}

#[test]
fn indexing_reads_and_writes_single_bits_and_ranges() {
    let mut b = bits("1010");
    assert!(b[0].0);
    assert!(!b[1].0);
    b[1] = Bit(true);
    assert_eq!(text(&b), "1110");
    assert_eq!(b[1..3].len(), 2);
}

#[test]
fn the_three_iterators_walk_in_index_order() {
    let mut b = bits("1001");
    let by_ref: String = (&b)
        .into_iter()
        .map(|x| if x.0 { '1' } else { '0' })
        .collect();
    assert_eq!(by_ref, "1001");
    for bit in &mut b {
        *bit = !*bit;
    }
    assert_eq!(text(&b), "0110");
    let owned: Vec<bool> = b.into_iter().map(|x| x.0).collect();
    assert_eq!(owned, [false, true, true, false]);
}

#[test]
fn mul_agrees_with_integer_multiplication() {
    for (a, b) in [(0u8, 5u8), (3, 7), (15, 15), (200, 1)] {
        let product = Bits::from(a) * Bits::from(b);
        assert_eq!(
            u128::from(&product),
            u128::from(a) * u128::from(b),
            "{a} * {b}"
        );
    }
}

#[test]
fn zero_and_one_are_one_bit_wide_and_keep_the_other_operand_width() {
    assert_eq!(text(&Bits::zero()), "0");
    assert_eq!(text(&Bits::one()), "1");
    assert_eq!(text(&(bits("0101") + Bits::zero())), "0101");
    assert_eq!(text(&(bits("0101") + Bits::one())), "0110");
}

#[test]
fn one_is_only_the_last_bit_set() {
    assert!(Bits::one().is_one());
    assert!(bits("0001").is_one());
    assert!(!bits("0011").is_one());
    assert!(!bits("1000").is_one());
    assert!(!Bits::new(&[]).is_one());
    assert!(!Bits::one().is_zero());
}

#[test]
fn shifting_a_borrowed_bits_leaves_the_original_alone() {
    let b = bits("0011");
    let shifted = &b << 1u32;
    assert_eq!(text(&shifted), "0110");
    assert_eq!(text(&b), "0011");
}

#[test]
fn checked_shl_by_exactly_the_length_gives_all_zeros() {
    use num_traits::CheckedShl;
    let shifted = bits("1011")
        .checked_shl(4)
        .expect("a shift by the length is allowed");
    assert_eq!(text(&shifted), "0000");
}

#[test]
fn bits_of_a_bits_is_a_copy() {
    use bitman::BitMan;
    let b = bits("1011");
    assert_eq!(text(&b.bits()), "1011");
}

#[test]
fn a_single_bit_displays_its_value() {
    assert_eq!(format!("{}", Bit(true)), "Bit(true)");
    assert_eq!(format!("{}", Bit(false)), "Bit(false)");
}

#[test]
fn bits_from_a_vec_of_bits_keeps_the_order() {
    let b = Bits::from(vec![Bit(true), Bit(false), Bit(true)]);
    assert_eq!(text(&b), "101");
}

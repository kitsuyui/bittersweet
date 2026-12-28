use bittersweet::bitline::{Bitline, Bitline1};

#[test]
fn test_bitline1_basics() {
    assert_eq!(Bitline1::as_empty(), false);
    assert_eq!(Bitline1::as_full(), true);
    assert_eq!(Bitline1::mask_01(), false);
    assert_eq!(Bitline1::mask_10(), true);
    assert_eq!(Bitline1::length(), 1);
    assert_eq!(Bitline1::bytes_length(), 1);

    assert!(false.is_empty());
    assert!(!true.is_empty());
    assert!(true.is_full());
    assert!(!false.is_full());

    assert_eq!(false.num_bits(), 0);
    assert_eq!(true.num_bits(), 1);
    assert_eq!(false.first_index(), None);
    assert_eq!(true.first_index(), Some(0));
    assert_eq!(false.last_index(), None);
    assert_eq!(true.last_index(), Some(0));
}

#[test]
fn test_bitline1_ranges_and_bit_ops() {
    assert_eq!(Bitline1::by_range(0, 0), false);
    assert_eq!(Bitline1::by_range(1, 1), false);
    assert_eq!(Bitline1::by_range(0, 1), true);

    assert_eq!(true.range(0, 1), true);
    assert_eq!(true.range(0, 0), false);
    assert_eq!(false.range(0, 1), false);

    assert!(true.includes(true));
    assert!(true.includes(false));
    assert!(false.includes(false));
    assert!(!false.includes(true));

    assert!(true.overlaps(true));
    assert!(!true.overlaps(false));
    assert!(!false.overlaps(false));

    assert_eq!(true.remove(true), false);
    assert_eq!(true.remove(false), true);
    assert_eq!(false.remove(true), false);

    assert_eq!(true.radius(0), true);
    assert_eq!(true.radius(1), false);
    assert_eq!(true.around(1), false);
    assert_eq!(true.with_around(1), true);

    assert_eq!(true.first_bit(), true);
    assert_eq!(false.first_bit(), false);
    assert_eq!(true.last_bit(), true);
    assert_eq!(true.first_bits(), true);
    assert_eq!(true.last_bits(), true);
    assert_eq!(true.filled_first_bit_to_last_bit(), true);
    assert_eq!(false.filled_first_bit_to_last_bit(), false);

    assert_eq!(true.left_rotate(3), true);
    assert_eq!(true.right_rotate(3), true);
    assert_eq!(true.bin_to_gray_code(), true);
    assert_eq!(true.gray_code_to_bin(), true);
    assert_eq!(true.bin_to_bit_reversal_permutation(), true);
    assert_eq!(true.bit_reversal_permutation_to_bin(), true);
    assert_eq!(true.two_bits_gray_code_rotation(), false);
}

#[test]
fn test_bitline1_access_rank_select() {
    assert_eq!(false.access(0), false);
    assert_eq!(true.access(0), true);
    assert_eq!(true.try_access(0), Some(true));
    assert_eq!(true.try_access(1), None);

    assert_eq!(false.rank_0(0), 0);
    assert_eq!(false.rank_0(1), 1);
    assert_eq!(true.rank_0(1), 0);
    assert_eq!(false.rank_1(1), 0);
    assert_eq!(true.rank_1(0), 0);
    assert_eq!(true.rank_1(1), 1);

    assert_eq!(false.rank_range_0(0, 1), 1);
    assert_eq!(false.rank_range_0(0, 0), 0);
    assert_eq!(true.rank_range_1(0, 1), 1);
    assert_eq!(true.rank_range_1(1, 1), 0);

    assert_eq!(false.select_0(0), Some(0));
    assert_eq!(false.select_0(1), None);
    assert_eq!(false.select_1(0), None);
    assert_eq!(true.select_1(0), Some(0));
    assert_eq!(true.select_1(1), None);
    assert_eq!(true.select_0(0), None);
    assert_eq!(true.select(0, true), Some(0));
    assert_eq!(false.select(0, false), Some(0));

    #[cfg(feature = "std")]
    {
        assert_eq!(false.bit_repr(), "0");
        assert_eq!(true.bit_repr(), "1");
    }
}

#[test]
#[should_panic(expected = "bit index out of range")]
fn test_bitline1_access_out_of_range() {
    let _ = true.access(1);
}

#[test]
#[should_panic(expected = "end index out of range")]
fn test_bitline1_by_range_out_of_range() {
    let _ = Bitline1::by_range(0, 2);
}

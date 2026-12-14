use fmode::{parse_mode, ModeError};

#[test]
fn zero_mode_is_normalized() {
    let parsed = parse_mode("0000").unwrap();
    assert!(parsed.is_normalized());
    assert_eq!(parsed.mode().octal(), "0000");
}

#[test]
fn type_bits_are_reported() {
    let parsed = parse_mode("100600").unwrap();
    assert!(!parsed.is_normalized());
    assert_eq!(parsed.mode().symbolic(), "rw-------");
}

#[test]
fn overflow_is_rejected() {
    assert_eq!(parse_mode("200000"), Err(ModeError::OutOfRange));
}

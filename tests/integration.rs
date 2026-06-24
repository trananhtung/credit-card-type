//! Integration tests exercising the public API of `credit-card-type`.

use credit_card_type::{brand, credit_card_type, get_type_info};

fn ids(number: &str) -> Vec<&'static str> {
    credit_card_type(number).iter().map(|c| c.type_).collect()
}

#[test]
fn known_test_card_numbers() {
    assert_eq!(ids("4111111111111111"), ["visa"]);
    assert_eq!(ids("5454545454545454"), ["mastercard"]);
    assert_eq!(ids("371449635398431"), ["american-express"]);
    assert_eq!(ids("6011000990139424"), ["discover"]);
    assert_eq!(ids("3566002020360505"), ["jcb"]);
    assert_eq!(ids("36259600000004"), ["diners-club"]);
    assert_eq!(ids("6200000000000005"), ["unionpay"]);
}

#[test]
fn type_as_you_go_disambiguation() {
    // grows more specific as digits arrive
    assert!(credit_card_type("3").len() >= 2); // amex / diners / jcb
    assert_eq!(ids("34"), ["american-express"]);
    assert_eq!(ids("37"), ["american-express"]);
    assert_eq!(ids("35"), ["jcb"]);
    assert_eq!(ids("30"), ["diners-club"]);
}

#[test]
fn all_brands_have_consistent_metadata() {
    for id in [
        brand::VISA, brand::MASTERCARD, brand::AMERICAN_EXPRESS, brand::DINERS_CLUB,
        brand::DISCOVER, brand::JCB, brand::UNIONPAY, brand::NARANJA, brand::VERVE,
        brand::MAESTRO, brand::ELO, brand::MIR, brand::HIPER, brand::HIPERCARD,
    ] {
        let info = get_type_info(id).expect("brand exists");
        assert_eq!(info.type_, id);
        assert!(!info.nice_type.is_empty());
        assert!(!info.lengths.is_empty());
        assert!(info.code.size == 3 || info.code.size == 4);
        assert!(info.match_strength.is_none());
    }
}

#[test]
fn empty_and_unknown() {
    assert_eq!(credit_card_type("").len(), 14);
    assert!(credit_card_type("9").is_empty());
}

use super::*;

fn rendered(text: &str) -> String {
    match run(text) {
        Ok(output) => output,
        Err(error) => panic!("unexpected failure: {error}"),
    }
}

fn failure(text: &str) -> String {
    match run(text) {
        Ok(_) => "none".to_owned(),
        Err(error) => error.to_string(),
    }
}

fn failure_bytes(bytes: &[u8]) -> String {
    match run_bytes(bytes.to_vec()) {
        Ok(_) => "none".to_owned(),
        Err(error) => error.to_string(),
    }
}

fn json_of(value: &Invoice) -> String {
    match serde_json::to_string(value) {
        Ok(output) => output,
        Err(error) => panic!("unexpected json error: {error}"),
    }
}

#[test]
fn the_sample_invoices() {
    assert_eq!(
        rendered("team 5 SAVE15\nbasic 3\nteam 2 CREDIT500\n"),
        "{\"subtotal\":5000,\"discount\":750,\"tax\":850,\"total\":5100}\n\
         {\"subtotal\":3100,\"discount\":0,\"tax\":620,\"total\":3720}\n\
         {\"subtotal\":5000,\"discount\":500,\"tax\":900,\"total\":5400}\n"
    );
}

#[test]
fn no_coupon_and_each_coupon() {
    assert_eq!(
        rendered("basic 1\n"),
        "{\"subtotal\":1500,\"discount\":0,\"tax\":300,\"total\":1800}\n"
    );
    assert_eq!(
        rendered("pro 4 SAVE15\n"),
        "{\"subtotal\":4000,\"discount\":600,\"tax\":680,\"total\":4080}\n"
    );
    assert_eq!(
        rendered("team 6 CREDIT500\n"),
        "{\"subtotal\":5900,\"discount\":500,\"tax\":1080,\"total\":6480}\n"
    );
    assert_eq!(Coupon::Save15.discount_for(4000), 600);
    assert_eq!(Coupon::Credit500.discount_for(1500), 500);
    assert_eq!(Coupon::Credit500.discount_for(300), 300);
}

#[test]
fn seat_limit() {
    assert_eq!(
        rendered("basic 1000000\n"),
        "{\"subtotal\":800000700,\"discount\":0,\"tax\":160000140,\"total\":960000840}\n"
    );
    for input in [
        "basic 1000001\n",
        "basic 99999999999999999999\n",
        "basic 9007199254740991\n",
    ] {
        assert_eq!(failure(input), "line 1: too many seats");
    }
}

#[test]
fn tax_rounding_at_a_half_cent() {
    assert_eq!(round_half_up(50, 100), 1);
    assert_eq!(round_half_up(49, 100), 0);
    assert_eq!(round_half_up(150, 100), 2);
    assert_eq!(round_half_up(2 * 20, 100), 0);
    assert_eq!(round_half_up(3 * 20, 100), 1);
}

#[test]
fn invoice_serializes_and_compares() {
    let invoice = Invoice {
        subtotal: 1500,
        discount: 0,
        tax: 300,
        total: 1800,
    };
    assert_eq!(
        invoice,
        Invoice {
            subtotal: 1500,
            discount: 0,
            tax: 300,
            total: 1800
        }
    );
    assert_ne!(
        invoice,
        Invoice {
            subtotal: 1500,
            discount: 0,
            tax: 300,
            total: 1801
        }
    );
    assert_eq!(
        json_of(&invoice),
        "{\"subtotal\":1500,\"discount\":0,\"tax\":300,\"total\":1800}"
    );
}

#[test]
fn each_bad_line_has_its_own_message() {
    let cases = [
        ("gold 2\n", "line 1: unknown plan"),
        ("basic\n", "line 1: malformed line"),
        ("basic two\n", "line 1: malformed line"),
        ("basic 0\n", "line 1: zero seats"),
        ("basic 2 BOGUS\n", "line 1: unknown coupon"),
        ("basic 2 SAVE15 extra\n", "line 1: malformed line"),
        ("basic 2\ngold 2\n", "line 2: unknown plan"),
        ("basic 2\n\n", "line 2: malformed line"),
    ];
    for (input, message) in cases {
        assert_eq!(failure(input), message);
    }
}

#[test]
fn non_breaking_spaces_are_not_whitespace() {
    assert_eq!(failure("\u{a0}basic 2\u{a0}\n"), "line 1: unknown plan");
}

#[test]
fn empty_and_late_bad_input_have_no_partial_output() {
    assert_eq!(rendered(""), "");
    assert_eq!(failure("basic 2\ngold 2\n"), "line 2: unknown plan");
}

#[test]
fn invalid_utf8_is_reported_before_any_line() {
    assert_eq!(failure_bytes(b"basic 1\n\xff"), "input is not valid UTF-8");
    assert_eq!(failure_bytes(b"gold 2\n\xff"), "input is not valid UTF-8");
}

#[test]
fn byte_order_mark_and_multibyte_text_are_ordinary_utf8() {
    assert_eq!(
        failure_bytes(b"\xef\xbb\xbfbasic 1\n"),
        "line 1: unknown plan"
    );
    assert_eq!(
        failure_bytes(b"basic 1 caf\xc3\xa9\n"),
        "line 1: unknown coupon"
    );
}

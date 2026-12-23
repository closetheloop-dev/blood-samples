use super::*;

const EXAMPLE_INPUT: &str = "hang | ok 42\nfail 7 | ok 31\nok 55 | fail 8\nfail 8 | fail 9\n";
const EXAMPLE_OUTPUT: &str = "1 ok 42 cancelled=1\n\
                              2 ok 31 cancelled=0\n\
                              3 ok 55 cancelled=0\n\
                              4 error 8 cancelled=0\n";

async fn rendered(text: &str) -> String {
    match run(text).await {
        Ok(output) => output,
        Err(error) => panic!("unexpected failure: {error}"),
    }
}

async fn failure(text: &str) -> String {
    match run(text).await {
        Ok(_) => "ok".to_owned(),
        Err(error) => error.to_string(),
    }
}

async fn failure_bytes(bytes: &[u8]) -> String {
    match run_bytes(bytes.to_vec()).await {
        Ok(_) => "ok".to_owned(),
        Err(error) => error.to_string(),
    }
}

#[tokio::test]
async fn the_four_cases() {
    assert_eq!(rendered(EXAMPLE_INPUT).await, EXAMPLE_OUTPUT);
}

#[tokio::test]
async fn rejected_inputs() {
    let cases = [
        ("ok 1 | ok 2\n", "line 1: two ok arms"),
        ("hang | fail 3\n", "line 1: hang without ok"),
        ("fail 3 | hang\n", "line 1: hang without ok"),
        ("hang | hang\n", "line 1: hang without ok"),
        ("what\n", "line 1: malformed line"),
        ("ok x | fail 1\n", "line 1: malformed line"),
    ];
    for (input, message) in cases {
        assert_eq!(failure(input).await, message);
    }
}

#[tokio::test]
async fn value_range() {
    assert_eq!(
        failure("ok 9007199254740992 | hang\n").await,
        "line 1: malformed line"
    );
    assert_eq!(
        rendered("ok 9007199254740991 | hang\n").await,
        "1 ok 9007199254740991 cancelled=1\n"
    );
}

#[tokio::test]
async fn all_fail_uses_source_order() {
    assert_eq!(
        rendered("fail 9 | fail 8\n").await,
        "1 error 9 cancelled=0\n"
    );
    assert_eq!(
        rendered("fail 8 | fail 9\n").await,
        "1 error 8 cancelled=0\n"
    );
}

#[tokio::test]
async fn cancellation_counter_is_one_when_hedge_returns() {
    assert_eq!(
        hedge(Arm::Hang, Arm::Ok { value: 42 }).await,
        HedgeResult {
            outcome: Outcome::Ok { value: 42 },
            cancelled: 1
        }
    );
    assert_eq!(
        hedge(Arm::Ok { value: 55 }, Arm::Hang).await,
        HedgeResult {
            outcome: Outcome::Ok { value: 55 },
            cancelled: 1
        }
    );
    assert_eq!(
        hedge(Arm::Fail { value: 7 }, Arm::Ok { value: 31 }).await,
        HedgeResult {
            outcome: Outcome::Ok { value: 31 },
            cancelled: 0
        }
    );
}

#[tokio::test]
async fn repeating_the_calls_gives_identical_results() {
    let first = rendered(EXAMPLE_INPUT).await;
    assert_eq!(first, EXAMPLE_OUTPUT);
    for _ in 0..100 {
        assert_eq!(rendered(EXAMPLE_INPUT).await, first);
    }
}

#[tokio::test]
async fn invalid_utf8_is_reported_before_any_line() {
    assert_eq!(
        failure_bytes(b"ok 1 | fail 2\n\xff").await,
        "input is not valid UTF-8"
    );
    assert_eq!(
        failure_bytes(b"what\n\xff").await,
        "input is not valid UTF-8"
    );
}

#[tokio::test]
async fn byte_order_mark_and_multibyte_text_are_ordinary_utf8() {
    assert_eq!(
        failure_bytes(b"\xef\xbb\xbfok 1 | fail 2\n").await,
        "line 1: malformed line"
    );
    assert_eq!(
        failure_bytes(b"ok 1 | fail caf\xc3\xa9\n").await,
        "line 1: malformed line"
    );
}

use super::*;

use proptest::prelude::*;
use proptest::test_runner::RngSeed;

#[test]
fn plain_assertions() {
    assert_eq!(add(3, 5), 8);
    assert!(commutes(17, 25));
}

#[test]
fn provided_services_stay_in_memory_and_start_at_zero() {
    let mut fs = MemFs::default();
    assert_eq!(write_read_fs(&mut fs, "hello"), "hello");
    assert_eq!(fs.read_text("/note.txt"), Some("hello".to_owned()));
    assert_eq!(fs.read_text("/missing"), None);
    assert_eq!(FixedClock.now(), 0);
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 100,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(20261222),
        ..ProptestConfig::default()
    })]

    #[test]
    fn addition_commutes(a in any::<u64>(), b in any::<u64>()) {
        prop_assert!(commutes(a, b));
    }
}

#[tokio::test]
async fn deterministic_concurrency() {
    let (a, b) = tokio::join!(async { 2u64 + 3 }, async { 4u64 * 5 });
    assert_eq!((a, b), (5, 20));
    assert_eq!(race_ok_demo().await, 41);
    assert!(cancel_probe().await);
    let tasks = section_14_tasks().await;
    assert!(tasks.contains("timeout = true, fast = 5\n"));
}

#[tokio::test]
async fn all_sections_and_single_section() {
    let all = render(&[]).await.expect("all sections render");
    assert!(all.starts_with("== 1. Values and strings ==\n"));
    assert!(all.ends_with("deterministic tasks = 5, 20\n"));
    let one = render(&["7".to_owned()]).await.expect("section 7 renders");
    assert_eq!(one, section_07_closures());
    assert_eq!(render(&["+7".to_owned()]).await, Ok(one));
    assert_eq!(render(&["0".to_owned()]).await, Err(2));
    assert_eq!(render(&["bad".to_owned()]).await, Err(2));
}

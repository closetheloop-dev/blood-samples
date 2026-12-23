use std::collections::{HashMap, VecDeque};

use proptest::prelude::*;
use proptest::test_runner::{RngSeed, TestError, TestRunner};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Put(u64),
    Take,
    Clear,
}

struct BrokenRing {
    cap: usize,
    slots: Vec<u64>,
    head: usize,
    len: usize,
}

impl BrokenRing {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            slots: vec![0; cap],
            head: 0,
            len: 0,
        }
    }
}

impl RingBuffer for BrokenRing {
    fn put(&mut self, value: u64) -> Reply {
        if self.len >= self.cap {
            return Reply::PutFull;
        }
        let raw = self.head + self.len;
        let at = if raw >= self.cap - 1 {
            raw - (self.cap - 1)
        } else {
            raw
        };
        self.slots[at] = value;
        self.len += 1;
        Reply::PutOk
    }

    fn take(&mut self) -> Reply {
        if self.len == 0 {
            return Reply::TakeEmpty;
        }
        let value = self.slots[self.head];
        self.head = (self.head + 1) % self.cap;
        self.len -= 1;
        Reply::Take { value }
    }

    fn clear(&mut self) -> Reply {
        self.head = 0;
        self.len = 0;
        Reply::ClearOk
    }

    fn contents(&self) -> Vec<u64> {
        (0..self.len)
            .map(|i| self.slots[(self.head + i) % self.cap])
            .collect()
    }
}

fn apply_action(ring: &mut impl RingBuffer, action: Action) -> Reply {
    match action {
        Action::Put(value) => ring.put(value),
        Action::Take => ring.take(),
        Action::Clear => ring.clear(),
    }
}

fn reference_step(reference: &mut Vec<u64>, cap: usize, action: Action) -> Reply {
    match action {
        Action::Put(value) => {
            if reference.len() < cap {
                reference.push(value);
                Reply::PutOk
            } else {
                Reply::PutFull
            }
        }
        Action::Take => {
            if reference.is_empty() {
                Reply::TakeEmpty
            } else {
                Reply::Take {
                    value: reference.remove(0),
                }
            }
        }
        Action::Clear => {
            reference.clear();
            Reply::ClearOk
        }
    }
}

fn agrees(mut ring: impl RingBuffer, cap: usize, ops: &[Action]) -> bool {
    let mut reference = Vec::new();
    for &op in ops {
        let expected = reference_step(&mut reference, cap, op);
        let actual = apply_action(&mut ring, op);
        if actual != expected || ring.contents() != reference {
            return false;
        }
    }
    true
}

#[derive(Debug, Clone)]
struct Scenario {
    cap: usize,
    ops: Vec<Action>,
}

fn action_strategy() -> impl Strategy<Value = Action> {
    prop_oneof![
        any::<u64>().prop_map(Action::Put),
        Just(Action::Take),
        Just(Action::Clear),
    ]
}

fn scenario_strategy() -> impl Strategy<Value = Scenario> {
    (
        1usize..=16,
        prop::collection::vec(action_strategy(), 0..=40),
    )
        .prop_map(|(cap, ops)| Scenario { cap, ops })
}

fn rendered(text: &str) -> String {
    match run(text) {
        Ok(output) => output,
        Err(error) => panic!("unexpected failure: {error}"),
    }
}

fn failure(text: &str) -> String {
    match run(text) {
        Ok(_) => "ok".to_owned(),
        Err(error) => error.to_string(),
    }
}

fn failure_bytes(bytes: &[u8]) -> String {
    match run_bytes(bytes.to_vec()) {
        Ok(_) => "ok".to_owned(),
        Err(error) => error.to_string(),
    }
}

#[test]
fn the_fixture() {
    let input =
        "cap 3\nput 10\nput 20\nput 30\nput 40\ntake\nput 40\ntake\ntake\ntake\nclear\ntake\n";
    let output = "put ok\nput ok\nput ok\nput full\ntake 10\nput ok\ntake 20\ntake 30\ntake 40\nclear ok\ntake empty\n";
    assert_eq!(rendered(input), output);
}

#[test]
fn capacities_one_and_two() {
    assert_eq!(
        rendered("cap 1\nput 7\nput 8\ntake\ntake\nput 9\ntake\n"),
        "put ok\nput full\ntake 7\ntake empty\nput ok\ntake 9\n"
    );
    assert_eq!(
        rendered("cap 2\nput 1\nput 2\nput 3\ntake\nput 3\ntake\ntake\n"),
        "put ok\nput ok\nput full\ntake 1\nput ok\ntake 2\ntake 3\n"
    );
}

#[test]
fn full_empty_wrap_around_and_clear_sequences() {
    assert_eq!(
        rendered("cap 2\ntake\nput 5\nclear\ntake\nput 6\nput 7\nclear\nput 8\ntake\n"),
        "take empty\nput ok\nclear ok\ntake empty\nput ok\nput ok\nclear ok\nput ok\ntake 8\n"
    );
    let mut ring = Ring::new(2);
    assert_eq!(ring.put(4), Reply::PutOk);
    assert_eq!(ring.put(5), Reply::PutOk);
    assert_eq!(ring.take(), Reply::Take { value: 4 });
    assert_eq!(ring.put(6), Reply::PutOk);
    assert_eq!(ring.contents(), [5, 6]);
    assert_eq!(ring.take(), Reply::Take { value: 5 });
    assert_eq!(ring.clear(), Reply::ClearOk);
    assert!(ring.contents().is_empty());
    assert_eq!(ring.put(9), Reply::PutOk);
    assert_eq!(ring.take(), Reply::Take { value: 9 });
}

#[test]
fn invalid_input() {
    assert_eq!(
        failure("cap 0\nput 1\n"),
        "line 1: capacity must be positive"
    );
    assert_eq!(
        failure("cap 1000001\nput 1\n"),
        "line 1: capacity too large"
    );
    assert_eq!(
        failure("cap 9007199254740991\nput 1\n"),
        "line 1: capacity too large"
    );
    assert_eq!(failure("put 1\n"), "line 1: missing cap");
    assert_eq!(failure("cap 2\nput\n"), "line 2: malformed line");
    assert_eq!(failure("cap 2\nput x\n"), "line 2: malformed line");
    assert_eq!(
        failure("cap 2\nput 9007199254740992\n"),
        "line 2: malformed line"
    );
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 200,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(20261222),
        ..ProptestConfig::default()
    })]

    #[test]
    fn random_capacities_and_operation_sequences_match_a_plain_vec(
        scenario in scenario_strategy()
    ) {
        prop_assert!(agrees(
            Ring::new(scenario.cap),
            scenario.cap,
            &scenario.ops
        ));
    }
}

#[test]
fn broken_ring_is_caught_and_shrinks() {
    use std::cell::{Cell, RefCell};

    let mut runner = TestRunner::new(ProptestConfig {
        cases: 200,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(20261222),
        ..ProptestConfig::default()
    });
    let first_failure: RefCell<Option<Scenario>> = RefCell::new(None);
    let shrink_calls = Cell::new(0usize);
    let result = runner.run(&scenario_strategy(), |scenario| {
        let failed = !agrees(BrokenRing::new(scenario.cap), scenario.cap, &scenario.ops);
        {
            let mut first = first_failure.borrow_mut();
            if first.is_none() {
                if failed {
                    *first = Some(scenario.clone());
                }
            } else {
                shrink_calls.set(shrink_calls.get() + 1);
            }
        }
        prop_assert!(!failed);
        Ok(())
    });
    let witness = match result {
        Err(TestError::Fail(_, witness)) => witness,
        other => panic!("expected the broken ring property to fail, got {other:?}"),
    };
    let first = match first_failure.into_inner() {
        Some(first) => first,
        None => panic!("expected a failing case to be recorded"),
    };
    assert!(shrink_calls.get() > 0, "expected shrinking attempts");
    assert!(
        witness.ops.len() < first.ops.len(),
        "expected a shorter witness: {first:?} -> {witness:?}"
    );
    assert!(
        witness.ops.len() <= 3,
        "expected a short witness, got {witness:?}"
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReplyKind {
    PutOk,
    PutFull,
    Take,
    TakeEmpty,
    ClearOk,
}

fn kind(reply: Reply) -> ReplyKind {
    match reply {
        Reply::PutOk => ReplyKind::PutOk,
        Reply::PutFull => ReplyKind::PutFull,
        Reply::Take { .. } => ReplyKind::Take,
        Reply::TakeEmpty => ReplyKind::TakeEmpty,
        Reply::ClearOk => ReplyKind::ClearOk,
    }
}

fn ok_kind(action: Action) -> ReplyKind {
    match action {
        Action::Put(_) => ReplyKind::PutOk,
        Action::Take => ReplyKind::Take,
        Action::Clear => ReplyKind::ClearOk,
    }
}

const MODEL_ACTIONS: [Action; 5] = [
    Action::Put(1),
    Action::Put(2),
    Action::Put(3),
    Action::Take,
    Action::Clear,
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct ModelState {
    cap: usize,
    items: Vec<u64>,
}

fn model_step(state: &ModelState, action: Action) -> Option<ModelState> {
    match action {
        Action::Put(value) => {
            if state.items.len() >= state.cap {
                return None;
            }
            let mut items = state.items.clone();
            items.push(value);
            Some(ModelState {
                cap: state.cap,
                items,
            })
        }
        Action::Take => {
            if state.items.is_empty() {
                return None;
            }
            Some(ModelState {
                cap: state.cap,
                items: state.items[1..].to_vec(),
            })
        }
        Action::Clear => Some(ModelState {
            cap: state.cap,
            items: Vec::new(),
        }),
    }
}

struct Conformance {
    states: usize,
    failure: Option<Vec<Action>>,
}

fn check_conformance<R: RingBuffer>(mut make_ring: impl FnMut(usize) -> R) -> Conformance {
    let initial = ModelState {
        cap: 3,
        items: Vec::new(),
    };
    let mut paths: HashMap<Vec<u64>, Vec<Action>> = HashMap::new();
    paths.insert(Vec::new(), Vec::new());
    let mut queue = VecDeque::new();
    queue.push_back((initial, Vec::new()));

    while let Some((state, path)) = queue.pop_front() {
        for action in MODEL_ACTIONS {
            let mut ring = make_ring(3);
            for &past in &path {
                let reply = apply_action(&mut ring, past);
                if kind(reply) != ok_kind(past) {
                    return Conformance {
                        states: paths.len(),
                        failure: Some(path),
                    };
                }
            }
            if ring.contents() != state.items {
                return Conformance {
                    states: paths.len(),
                    failure: Some(path),
                };
            }
            let next = model_step(&state, action);
            let reply = apply_action(&mut ring, action);
            let expected_kind = match (&next, action) {
                (None, Action::Put(_)) => ReplyKind::PutFull,
                (None, Action::Take) => ReplyKind::TakeEmpty,
                _ => ok_kind(action),
            };
            let expected_items = next.as_ref().map_or(&state.items, |next| &next.items);
            if kind(reply) != expected_kind || ring.contents() != *expected_items {
                let mut failure = path.clone();
                failure.push(action);
                return Conformance {
                    states: paths.len(),
                    failure: Some(failure),
                };
            }
            if let Some(next) = next
                && !paths.contains_key(&next.items)
            {
                let mut next_path = path.clone();
                next_path.push(action);
                paths.insert(next.items.clone(), next_path.clone());
                queue.push_back((next, next_path));
            }
        }
    }
    Conformance {
        states: paths.len(),
        failure: None,
    }
}

#[test]
fn exhaustive_model_conforms_and_reaches_40_states() {
    let result = check_conformance(Ring::new);
    assert!(
        result.failure.is_none(),
        "unexpected failure: {:?}",
        result.failure
    );
    assert_eq!(result.states, 40);
}

#[test]
fn exhaustive_model_catches_the_broken_ring() {
    let result = check_conformance(BrokenRing::new);
    assert!(result.failure.is_some());
}

#[test]
fn invalid_utf8_is_reported_before_any_line() {
    assert_eq!(
        failure_bytes(b"cap 2\nput 1\n\xff"),
        "input is not valid UTF-8"
    );
    assert_eq!(failure_bytes(b"cap 0\n\xff"), "input is not valid UTF-8");
}

#[test]
fn byte_order_mark_and_multibyte_text_are_ordinary_utf8() {
    assert_eq!(
        failure_bytes(b"\xef\xbb\xbfcap 2\nput 1\n"),
        "line 1: malformed line"
    );
    assert_eq!(
        failure_bytes(b"cap 2\nput caf\xc3\xa9\n"),
        "line 2: malformed line"
    );
}

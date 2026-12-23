use super::*;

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

#[test]
fn the_sample() {
    assert_eq!(
        rendered("+ milk\n+ bread\n+ eggs\n- 1\nu\n+ jam\n"),
        "milk\nbread\neggs\njam\nversions 4\n"
    );
}

#[test]
fn undo_with_empty_history() {
    assert_eq!(rendered("u\n"), "versions 0\n");
}

#[test]
fn consecutive_undos() {
    assert_eq!(rendered("+ a\n+ b\n+ c\nu\nu\n"), "a\nversions 1\n");
}

#[test]
fn deleting_first_and_last_lines() {
    assert_eq!(rendered("+ a\n+ b\n+ c\n- 2\n- 0\n"), "b\nversions 5\n");
}

#[test]
fn restored_snapshot_keeps_its_original_text() {
    assert_eq!(rendered("+ original\n- 0\nu\n"), "original\nversions 1\n");
}

#[test]
fn failed_delete_leaves_document_and_history_untouched() {
    let mut editor = Editor::new();
    assert_eq!(
        editor.apply(Change::Append {
            text: "a".to_owned()
        }),
        Ok(())
    );
    assert_eq!(
        editor.apply(Change::Append {
            text: "b".to_owned()
        }),
        Ok(())
    );
    let before = editor.render();
    assert_eq!(
        editor.apply(Change::Delete { at: 9 }),
        Err(InputError::NoLine { at: 9 })
    );
    assert_eq!(editor.render(), before);
    assert_eq!(editor.undo.len(), 2);
}

#[test]
fn bad_commands_and_missing_lines_error() {
    assert_eq!(failure("+ a\nwat\n"), "line 2: malformed command");
    assert_eq!(
        failure("+ a\n- 9007199254740993\n"),
        "line 2: malformed command"
    );
    assert_eq!(failure("+ a\n- 100000000\n"), "no line 100000000");
    assert_eq!(failure("+ a\n- 9\n"), "no line 9");
}

#[test]
fn double_plus_delete_is_malformed() {
    assert_eq!(failure("+ a\n- ++1\n"), "line 2: malformed command");
}

use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

enum Entry {
    Dir,
    File(String),
}

#[derive(Default)]
struct MemFs {
    entries: BTreeMap<PathBuf, Entry>,
}

impl MemFs {
    fn put(&mut self, path: &str, text: &str) {
        let path = PathBuf::from(path);
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir.as_os_str().is_empty() {
                break;
            }
            self.entries.entry(dir.to_path_buf()).or_insert(Entry::Dir);
            parent = dir.parent();
        }
        self.entries.insert(path, Entry::File(text.to_owned()));
    }
}

impl Fs for MemFs {
    fn read_text(&self, path: &Path) -> io::Result<String> {
        match self.entries.get(path) {
            Some(Entry::File(text)) => Ok(text.clone()),
            _ => Err(io::Error::new(io::ErrorKind::NotFound, "missing")),
        }
    }

    fn exists(&self, path: &Path) -> bool {
        self.entries.contains_key(path)
    }
}

fn run_site(root: &str, fs: &impl Fs) -> Result<String, InputError> {
    run_with(&[root.to_owned()], fs)
}

#[test]
fn the_fixture_site() {
    let site = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/site");
    assert_eq!(
        run(&[site.to_string_lossy().into_owned()]),
        Ok("index.html -> about.html: ok\n\
            index.html -> missing.html: broken\n\
            about.html -> index.html: ok\n\
            about.html -> ../outside.html: unsafe\n\
            4 links: 2 ok, 1 broken, 1 unsafe\n"
            .to_owned())
    );
}

#[test]
fn a_link_into_a_subdirectory() {
    let mut fs = MemFs::default();
    fs.put(
        "/subsite/links.txt",
        "pages/index.html -> ../images/pic.png\n",
    );
    fs.put("/subsite/pages/index.html", "");
    fs.put("/subsite/images/pic.png", "");
    assert_eq!(
        run_site("/subsite", &fs),
        Ok("pages/index.html -> ../images/pic.png: ok\n\
            1 links: 1 ok, 0 broken, 0 unsafe\n"
            .to_owned())
    );
}

#[test]
fn an_escaping_target_whose_file_exists_is_unsafe() {
    let mut fs = MemFs::default();
    fs.put("/outside.html", "");
    fs.put("/site/links.txt", "about.html -> ../outside.html\n");
    fs.put("/site/about.html", "");
    assert_eq!(
        run_site("/site", &fs),
        Ok("about.html -> ../outside.html: unsafe\n\
            1 links: 0 ok, 0 broken, 1 unsafe\n"
            .to_owned())
    );
}

#[test]
fn an_empty_manifest() {
    let mut fs = MemFs::default();
    fs.put("/empty/links.txt", "");
    assert_eq!(
        run_site("/empty", &fs),
        Ok("0 links: 0 ok, 0 broken, 0 unsafe\n".to_owned())
    );
}

#[test]
fn a_malformed_line() {
    let mut fs = MemFs::default();
    fs.put("/bad/links.txt", "index.html about.html\n");
    assert_eq!(
        run_site("/bad", &fs),
        Err(InputError::Malformed { line: 1 })
    );
    assert_eq!(
        InputError::Malformed { line: 1 }.to_string(),
        "line 1: malformed link"
    );
}

#[test]
fn a_missing_manifest_is_a_typed_error() {
    let fs = MemFs::default();
    assert_eq!(check("/absent", &fs), Err(InputError::ReadManifest));
    assert_eq!(run_site("/absent", &fs), Err(InputError::ReadManifest));
    assert_eq!(
        InputError::ReadManifest.to_string(),
        "cannot read links.txt"
    );
}

#[test]
fn usage_needs_one_nonempty_site() {
    let fs = MemFs::default();
    assert_eq!(run_with(&[], &fs), Err(InputError::Usage));
    assert_eq!(run_with(&["".to_owned()], &fs), Err(InputError::Usage));
}

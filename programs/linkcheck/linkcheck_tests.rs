use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

enum Entry {
    Dir,
    File(Vec<u8>),
}

#[derive(Default)]
struct MemFs {
    entries: BTreeMap<PathBuf, Entry>,
}

impl MemFs {
    fn put(&mut self, path: &str, text: &str) {
        self.put_bytes(path, text.as_bytes());
    }

    fn put_bytes(&mut self, path: &str, bytes: &[u8]) {
        let path = PathBuf::from(path);
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir.as_os_str().is_empty() {
                break;
            }
            self.entries.entry(dir.to_path_buf()).or_insert(Entry::Dir);
            parent = dir.parent();
        }
        self.entries.insert(path, Entry::File(bytes.to_vec()));
    }
}

impl Fs for MemFs {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        match self.entries.get(path) {
            Some(Entry::File(bytes)) => Ok(bytes.clone()),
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

#[test]
fn an_invalid_utf8_manifest_is_an_error() {
    let mut fs = MemFs::default();
    fs.put_bytes("/bad/links.txt", b"index.html -> about.html\n\xff");
    assert_eq!(run_site("/bad", &fs), Err(InputError::InvalidUtf8));
    assert_eq!(
        InputError::InvalidUtf8.to_string(),
        "links.txt is not valid UTF-8"
    );
    fs.put_bytes("/bad2/links.txt", b"not a link\n\xff");
    assert_eq!(run_site("/bad2", &fs), Err(InputError::InvalidUtf8));
}

#[test]
fn a_byte_order_mark_is_an_ordinary_character() {
    let mut fs = MemFs::default();
    fs.put_bytes("/bom/links.txt", b"\xef\xbb\xbfindex.html -> about.html\n");
    fs.put("/bom/about.html", "");
    assert_eq!(
        run_site("/bom", &fs),
        Ok("\u{feff}index.html -> about.html: ok\n1 links: 1 ok, 0 broken, 0 unsafe\n".to_owned())
    );
}

#[test]
fn valid_multibyte_text_in_link_names_works() {
    let mut fs = MemFs::default();
    fs.put("/utf/links.txt", "café.html -> naïve.html\n");
    fs.put("/utf/naïve.html", "");
    assert_eq!(
        run_site("/utf", &fs),
        Ok("café.html -> naïve.html: ok\n1 links: 1 ok, 0 broken, 0 unsafe\n".to_owned())
    );
}

#[test]
fn a_nul_byte_in_a_source_or_target_is_a_malformed_line() {
    let cases = [
        ("in\0dex.html -> about.html\n", 1usize),
        ("index.html -> about\0.html\n", 1),
        ("index.html -> about.html\nin\0dex.html -> about.html\n", 2),
    ];
    for (text, line) in cases {
        let mut fs = MemFs::default();
        fs.put("/bad/links.txt", text);
        assert_eq!(run_site("/bad", &fs), Err(InputError::Malformed { line }));
        assert_eq!(
            InputError::Malformed { line }.to_string(),
            format!("line {line}: malformed link")
        );
    }
}

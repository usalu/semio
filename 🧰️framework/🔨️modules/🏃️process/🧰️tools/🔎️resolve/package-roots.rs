use std::path::{Path, PathBuf};

/// 📦 Visits declared roots in order and expands each wildcard in UTF-8 byte order when reached.
pub fn package_roots<'a>(workspace: &'a Path, roots: impl IntoIterator<Item = &'a str> + 'a) -> impl Iterator<Item = PathBuf> + 'a {
    roots.into_iter().flat_map(move |pattern| {
        let wildcard = pattern.split_once("/*");
        let literal = wildcard.is_none().then(|| workspace.join(pattern));
        let expanded = wildcard.map(|(head, tail)| {
            let parent = workspace.join(head);
            let mut names: Vec<_> = std::fs::read_dir(&parent).into_iter().flatten().filter_map(Result::ok)
                .filter_map(|entry| entry.file_name().into_string().ok()).collect();
            names.sort_unstable();
            let suffix = tail.trim_start_matches('/');
            names.into_iter().map(move |name| {
                let mut path = parent.join(name);
                path.push(suffix);
                path
            })
        });
        literal.into_iter().chain(expanded.into_iter().flatten())
    })
}

#[cfg(test)]
#[test]
fn package_roots_expand_only_when_reached() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔎️resolve/package-roots.json")).unwrap();
    let workspace = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
        .join(format!("repo-package-roots-{}", std::process::id()));
    std::fs::create_dir(&workspace).unwrap();
    let paths = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap());
    let mut roots = package_roots(&workspace, paths("packageRoots"));
    let first = roots.next().unwrap();
    for name in paths("publishedAfterFirst") { std::fs::create_dir_all(workspace.join(name)).unwrap(); }
    let actual: Vec<_> = std::iter::once(first).chain(roots).collect();
    std::fs::remove_dir_all(&workspace).unwrap();
    assert_eq!(actual, paths("expected").map(|name| workspace.join(name)).collect::<Vec<_>>());
}

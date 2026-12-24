# Files below a symlinked folder are treated as real files (2026-12-22)

Found while reviewing the sync fix. It exists in today's live source and is **not** caused or fixed by `sync-backlog-1222b.patch`. Read from the code; the test below has not been run.

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`.

## Cause
The Rust daemon looks at a path with `fs::symlink_metadata(<worktree>/<path>)`. That call does not follow a link in the *last* part of the path, but it does follow every folder before it. Nothing checks the parents.

- Publish: `🔄️engine-refresh/📮️publish/🦀️.rs:311` (`metas`), and `stamp_of` in the same file.
- Apply: `put`, `link` and `remove` in `🛬️engine-follow/🦀️.rs`.

The TypeScript twin has the check: `ancestryOf` (`🟦️.ts:1777`) answers `symlink-in-the-way`, and `observe` (`:1937`) then counts the path as missing. The Rust daemon has no counterpart.

## What goes wrong
| Situation | Result |
|---|---|
| `mv docs real && ln -s real docs` | `docs/one.md` still resolves, with the same size and time, so it counts as unchanged. Its delete is never published. Other machines keep the folder `docs`, and the link `docs` waits there for good. |
| Then `real/one.md` is edited | `docs/one.md` counts as edited too and is published as a file. |
| A put for `docs/one.md` arrives where `docs` is a link | From the code: it is written through the link into `real/one.md` and **can replace that file's content**. This is the serious case. |

## Fix (not written)
One function in the boundary module, twin of `ancestryOf`: is a parent of this path, below the worktree, a link or a file?
- Publish: such a path counts as gone, so its delete is published. The delete breaker still judges it.
- Apply: `put`, `link` and `remove` return `Skipped` below a link, until the newer event that made or removed the link has been applied.

Cost: one `lstat` per parent folder, remembered for the pass.

## Test
Fixture `⚙️engine/🧪️tests/🧫️fixtures/🔗️linked-parent.json`, for both languages:

```json
{"folder": "docs", "target": "real", "file": "one.md", "text": "one\n", "edit": "one, edited\n", "stale": "from the old folder\n"}
```

Scenario for `⚙️engine/🧪️tests/🦀️.rs`:

```rust
/// 🔗️ A folder that was moved and left a link in its place: its old paths are deleted everywhere, an edit behind the link is published once, and nothing is ever written through the link.
#[cfg(unix)]
#[test]
fn a_file_below_a_link_is_no_file_of_the_tree() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔗️linked-parent.json")).unwrap();
    let text = |key: &str| fixture[key].as_str().unwrap();
    let (old, new) = (format!("{}/{}", text("folder"), text("file")), format!("{}/{}", text("target"), text("file")));
    let store = temp("linkedstore");
    let (mut a, mut b) = (Replica::open(settings_of("a", &store)).unwrap(), Replica::open(settings_of("b", &store)).unwrap());
    let (from, to) = (a.settings.worktree.clone(), b.settings.worktree.clone());
    put(&from, &old, text("text"), 1_700_000_000);
    a.publish_all().unwrap();
    b.follow_once().unwrap();

    fs::rename(from.join(text("folder")), from.join(text("target"))).unwrap();
    std::os::unix::fs::symlink(text("target"), from.join(text("folder"))).unwrap();
    a.publish_all().unwrap();
    assert!(matches!(a.manifest[&old].operation, semio_framework_replica_journal::event::Operation::Delete), "the old path is gone");
    b.follow_once().unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_link(to.join(text("folder"))).unwrap(), PathBuf::from(text("target")));
    assert_eq!(b.open_queue(), 0, "the link does not wait for ever");

    put(&from, &new, text("edit"), 1_700_000_100);
    assert_eq!(a.publish_all().unwrap().published, 1, "one edit, one event");
    b.follow_once().unwrap();

    let mut c = Replica::open(settings_of("c", &store)).unwrap();
    put(&c.settings.worktree, &old, text("stale"), 1_700_000_200);
    c.publish_paths(&[old.clone()]).unwrap();
    b.follow_once().unwrap();
    assert_eq!(fs::read_to_string(to.join(&new)).unwrap(), text("edit"), "nothing is written through the link");
}
```

Expected on today's source: fails at the first assertion.

## State
Open. It touches publish and apply, which `g1-server` is merging (`g1-server-1296`), so it belongs in that merge or right after it, not in the live tree now.

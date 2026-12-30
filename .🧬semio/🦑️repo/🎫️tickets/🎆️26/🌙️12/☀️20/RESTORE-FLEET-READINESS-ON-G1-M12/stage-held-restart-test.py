"""🔁 Add a held-restart positive test while keeping the completion failure visible."""

from pathlib import Path
import difflib
import hashlib

HERE = Path(__file__).parent
GENERATED = HERE / "🗑️generated"
PATH = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🧪️tests/🦀️.rs")
STAGED = GENERATED / "n5" / "tree" / PATH
BASE_SHA = "b357d5e46751e8cb0002732f87d506a059ce514640009f0e6d85d886dc424ed9"


def change(data, before, after):
    """🔐 Replace one exact fixture anchor."""
    if data.count(before) != 1:
        raise ValueError(f"fixture anchor mismatch: {before[:80]}")
    return data.replace(before, after, 1)


def main():
    """🧪 Keep the completion case, and separately test receipt across a retained marker."""
    old = STAGED.read_bytes()
    if hashlib.sha256(old).hexdigest() != BASE_SHA:
        raise ValueError("the diagnostic stage has changed")
    source = old.decode()
    data = change(source, "    marker: &Path,\n    store: &Path,",
                  "    marker: &Path,\n    marker_clears: bool,\n    store: &Path,")
    data = change(data, "        if fs::read_to_string(path).is_ok_and(|text| text == expected) && completed {",
                  "        let marker_ready = if marker_clears { completed } else { fs::read_to_string(marker).is_ok_and(|text| text == \"{}\") };\n"
                  "        if fs::read_to_string(path).is_ok_and(|text| text == expected) && marker_ready {")
    data = change(data, "fn held_daemon_finishes_rebaseline_and_follows_after_restart_without_source_events() {\n",
                  "fn held_daemon_finishes_rebaseline_and_follows_after_restart_without_source_events() {\n"
                  "    check_restart_with_marker(true);\n"
                  "}\n\n"
                  "/// 🔁 Demonstrates receive progress on both daemon boots with the marker still active.\n"
                  "#[test]\n"
                  "fn held_daemon_receives_after_restart_while_rebaseline_remains_active() {\n"
                  "    check_restart_with_marker(false);\n"
                  "}\n\n"
                  "fn check_restart_with_marker(marker_clears: bool) {\n")
    data = change(data, '"peer before restart\\n", &marker, &store, deadline',
                  '"peer before restart\\n", &marker, marker_clears, &store, deadline')
    data = change(data, '"peer after restart\\n", &marker, &store,',
                  '"peer after restart\\n", &marker, marker_clears, &store,')
    data = change(data, "    source_journal_is_empty(&store).unwrap();\n    assert_eq!(fs::read_to_string(&local).unwrap(),",
                  "    source_journal_is_empty(&store).unwrap();\n"
                  "    if !marker_clears { assert_eq!(fs::read_to_string(&marker).unwrap(), \"{}\"); }\n"
                  "    assert_eq!(fs::read_to_string(&local).unwrap(),")
    patch = "".join(difflib.unified_diff(source.splitlines(keepends=True), data.splitlines(keepends=True), f"a/{PATH}", f"b/{PATH}"))
    with (GENERATED / "native-hold-restart-retained-marker.patch").open("x") as handle:
        handle.write(patch)
    if STAGED.read_bytes() != old:
        raise ValueError("fixture changed before staging")
    replacement = STAGED.with_suffix(".confirm")
    with replacement.open("xb") as handle:
        handle.write(data.encode())
    replacement.replace(STAGED)
    print("base", BASE_SHA, "test", hashlib.sha256(data.encode()).hexdigest())


if __name__ == "__main__":
    main()

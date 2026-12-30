# Bookmark indentation and saved expansion — 12:09 UTC

The public outline window's “Nest under previous” action dispatches `edit-outline` with `indent`. A newly created bookmark starts with `open = false`; the old indent branch appended its first child without opening it. The PDF lowerer writes a negative `/Count` for that parent, while the editor's `child` operation explicitly opens its parent. The editor lists all children regardless of saved expansion, so the resulting collapse becomes visible in other readers after Save.

The narrow change opens the previous item only when it had no children before indentation; it preserves an existing parent's open or closed state and keeps child order. Three shared neutral cases cover a new leaf, an existing closed subtree and an existing open subtree; the native test exercises the real `edit_outline` result. In-memory pypdf-produced files and both pypdf and PyMuPDF independently verify the signed `/Count`, parent expansion and child order for the same cases. These reader controls do not execute the product serializer.

The source gate was red before the change because the new-parent guard was absent, then passed after it. Pinned rustc parsed both full Rust files and no-codegen typechecked the exact editor function and native test against small stubs. The full crate test and actual product Save/reopen have not run, and no browser or full build was launched.

Files: page/🧭️navigation/🦀️.rs; page/🧪️tests/🔬️unit/🧭️navigation/🦀️.rs and 🧪️outline-indent.json; ticket `bookmark-indent-source-check.cjs` and `bookmark-indent-reader-oracle.py`.

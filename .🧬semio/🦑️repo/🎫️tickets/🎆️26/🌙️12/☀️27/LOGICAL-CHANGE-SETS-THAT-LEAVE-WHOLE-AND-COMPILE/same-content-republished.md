# The hub publishes manifests again although nothing changed (found 27 December, 12:48)

- 12:40:09 and 12:45:37 to 12:45:40: the hub published 21 `Cargo.toml` and `Cargo.lock` files. Each has the content that already was the newest version; the base named is an older one. All 21 files on live equal it, and they were last written between 22 December and 27 December 11:30.
- Not a release of held versions: none of these contents was ever in the hold list, and a release publishes nothing of its own.
- It repeats about every 5 to 6 minutes with 2 to 26 files, almost 2,300 a day (25 December 2,262, 26 December 2,278, 27 December until 12:48 1,396). Other machines: 12 or fewer a day.
- Harmless for the content. It costs journal lines, and every tool that takes "published" for "changed" is misled, as I was at first.
- Cause not known. The base says that the hub's own notes about these files still name an older version.

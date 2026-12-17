# F4 ban sweep: shared-worktree and docs

- Watchdog: `🐚️.sh` lost `hdiutil`/`diskutil` evidence grabs, `image_devices`, `detach_images`, the `devices` command; the `detach` action now only captures evidence. Policy `skip.detachSkipPrefix` removed (policy, schema, test); detach texts reworded.
- Tests: watchdog hdiutil-listing test removed; hidden-spawn fixture dropped `hdiutil`/`diskutil` and uses `vm_stat`; relocate test uses `fixed.dir`.
- Docs: shared-worktree README, repo README (EN/DE: silence section, UDIF/dmg paragraph, tool lists, test lists), build-guide (EN/DE).
- Boot entry `🔁️replica/🥾️entry` and `🔁️replica/🔄️native/🦀️.rs`: no image attach/detach found.
- Not run: tests.

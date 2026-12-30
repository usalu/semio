# The removal law (22 Dec, ab80760a)

Law: `L/🏗️build/🧹️cache-gc/🚪️removal-door/🧪️tests/` (`🔣️.json`, `📋️listed.json`, `🟦️.test.ts`), L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## The former 48 open files

None is open. 38 carry a class with a reason and their number of removal calls (a new or lost call turns the law red), 9 now pass the door, 1 (`removeCacheRootV1`, no caller) was deleted.

Classes: `temporary` (only what the call made), `records` (only the module's own locks, leases, claims, pins, journals, receipts; on release, supersession or expiry), `empty` (only empty folders, machine-checked), `destination` (the file the caller asked to have written), `fixture` (a test harness).

`records` is a fourth class beside the three asked for: many of these files live in machine-wide folders but hold no content, only bookkeeping. Guarding each lock release would fill the 8 MiB collector journal and push out the removals worth knowing.

Newly behind the door: dependency stale temporaries, `removeCargoGcTreeV1` (when a root is given: every collector removal), cargo admissions, incremental directories dropped for growth, unit declarations, component runs, stale build journals, session stages, source-cut products. Where the removal is housekeeping inside a build or an install, a refusal keeps the file instead of failing the build.

## Outside the eight roots: listed, not classified

`📋️listed.json`: 178 script files (host capacity, `🏃️process`, shared worktree) and 62 Rust files with `remove_dir_all` (repo product and `🏃️process`, `cfg(test)` blocks ignored). A new remover there turns the law red. Not done: a class per file. Not covered in Rust: files that only call `remove_file` / `remove_dir` (142).

## Finding: the native collectors have no door

The Rust removers are outside both the TypeScript door and the scratch-checkout guard. Collectors among them that remove cached content from shared folders:

- `🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/` (`🦀️.rs`, `🌱️incremental`, `🎯️targets`, `🏜️idle-targets`, `🧩️runs`, `🧹️apply`, `🧽️prune`), `🚰️gc-once/🖼️images`, `🛤️lanes`, `🛰️broker`
- `🏗️build/🩺️doctor/🔎️probes/` (`🦀️.rs` repairs, `💾️storage/{📏️cap,📜️journal,🕸️retirement,🗑️orphans}`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/.../serving.rs` (retire)
- `💻️client/🔌️mcp/📥️installation/🧬️generation/` (retirement of installed generations)
- `🤝️shared-worktree/🔁️replica/🛟️supervisor/🔏️code` (prune), `🗜️compaction`

A native door (same rule, same journal) is the open piece of work; it needs Rust builds.

## Not checked

The closure laws were not run against the new static imports of the door in the compiler-wrapper modules.

## The removers' tests after the door (22 Dec 19:45)

Run under a0ec3b's scratch-HOME preload and `sandbox-exec` (no write below `/Users` except `.cache/scratch`, no network, no foreign signals), `cargo`/`rustc` shimmed to refuse. Left out: the files of the unchecked list that `real-home-audit.md` does not call safe.

| Group | pass | fail |
| --- | --- | --- |
| disk-recovery | 104 | 17 |
| cas | 223 | 7 |
| cache-gc | 265 | 5 |
| watermark | 102 | 0 |
| fleet-collect | 95 | 4 |
| retirement | 17 | 1 |
| unit-cache gc | 134 | 10 |
| dependencies | 59 | 95 |

The failing files were run again with the door and the scratch guard neutralised: the door caused two failures (full-disk first collection in a throwaway home, orphan-image port with an invented image path), both fixed and green (44 of 44 with the two law files). One more, the unit-cache cancellation test, fails only in the combined batch with the guard on and passes alone and in its group. All other failures are there without the door; their causes are not diagnosed. 88 in dependencies say `Bounded physical Source revision required` for `🕸️graph/🕰️generations/🧬️schema/🔣️.json`, which was being edited during the run. Others are the sandbox (`ps`, `hdiutil`), or missing exports (`🌡️partition`, `removeTreeResilientV1`, `staleDaemonDecisionV1`).

## A clean-up that is refused every time

`warden-says-refused.patch` (not applied, turn 14, `git apply --check` passes): after 3 failed clean-ups in a row the warden logs one line, and `repo capacity status` shows it (TypeScript and native, en/de, with the way out). The TypeScript side was checked against the patched modules (5 cases); the Rust line and its test need the build. `repo fleet status` and `repo doctor` show no warden disk state today and are not changed: a doctor finding needs a probe, a rule and fixtures.

## The native door (turn 14, not applied, not compiled)

`native-removal-door.patch`: crate `semio-framework-repo-removal-door` beside the TypeScript door, same guard and journal schema documents (`include_str!`), refusal in en and de, exit code 3 through `refused_exit()` in the CLI entrypoint. A cargo test binary never writes the journal of the user. Collectors in 20 files call it; the other 49 entries carry class and reason in `🧪️tests/🦀️native.json`, which replaces the unclassified native list of `📋️listed.json`.

Checked: all Rust files parse (rustfmt), manifests parse (TOML), every owner manifest of a wired file declares the dependency, the law and its red case hold on the patched tree (1687 files). Not checked: any compile, `Cargo.lock` (the new member needs a lock update), the Rust tests, clippy and unused-import warnings.

Unbuilt files with removals (no crate declares them): `🌱️incremental`, `🏜️idle-targets`, `🚰️gc-once/🖼️images`, `🩺️doctor/🔎️probes/💾️storage/{📏️cap,📜️journal,🕸️retirement,🗑️orphans}`. They take the door when they are wired in.

Limit: the law and the door cover removals of folders (`remove_dir_all`) plus the single-file removals inside the collectors wired here; other `remove_file` sites and renames are not listed.

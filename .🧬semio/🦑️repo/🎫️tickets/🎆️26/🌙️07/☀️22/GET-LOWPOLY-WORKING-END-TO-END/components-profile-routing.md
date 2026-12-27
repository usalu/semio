# Components Profile Routing

The public native façade now inserts `--configuration=release` or `--configuration=prototype` before the argument separator when `components describe` explicitly selects that profile. It forwards the original describe arguments unchanged. An omitted profile and other component verbs preserve their previous mode selection. Invalid profile values remain with the owning describe parser for refusal.

Changed files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🦀️.rs`, its `🧪️tests/🦀️.rs`, `🧪️tests/🔣️.json`, `🧪️tests/🟦️.ts` and `🧪️tests/🧫️fixtures/🔣️.json`; retained ticket oracle `profile-routing-oracle.test.ts`.

The installed CLI's pre-change dry run showed the release profile only after `--` and no owning-target configuration. A lightweight Rust harness compiled the actual planner module via `repo tools exec --light rustc`; the retained Bun oracle compared five language-neutral cases with the actual planner and independent Commander parsing: 1 test passed, 21 assertions. A separate focused Commander test passed all five cases. Permanent Rust fixture coverage is authored but the full native suite was not run.

The installed repo binary was not rebuilt on this track and still prints the old public dry-run plan; the passing harness exercises the changed source directly, not the installed binary. No build or browser action was started.

# Pre-launch `cargo check` gate (design, 14 Dec)

## Goal
Before any slow build or launch (dev playground, native build, install, release build), run `cargo check --keep-going` over the closure of the target being launched. It uses the unit cache and reports every rustc diagnostic with crate, file, line and code, not only "could not compile X". It must finish in minutes. A broken closure must stop the launch before the hour-long build starts.

## Where launches start (found by reading, not yet wired)
- `🦑️repo/🔨️modules/🎛️dashboard/🎮️registry/🚀️resolve-and-launch/🦀️.rs`: `Registry::resolve` -> `resolve_with` -> `launch`. It turns an invocation into a `Launch { processes, requires, ... }`. Compounds list members, and `process(...)` builds each member. This is the one place every dev-playground or compound launch passes, so the gate is a derived `requires` member placed before the first process whose command `invokes_build`.
- `🦑️repo/🔨️modules/🚀️launcher/📥️install` is the install path. It is the second entry point, because install compiles the repo binary.
- `🦑️repo/🔨️modules/🔩️native/🥾️bootstrap` is the native build/setup stage. Workers fail here (the `native` setup stage), so the gate also guards it.
- Still to confirm when the freeze lifts: the release-build verb in the invocation catalog (`🧱️invocation-catalog`).

## Schema first
A new record `PrelaunchCheck` in the repo schema folder, with these fields:
- `target` (the project or component being launched)
- `closure` (crates resolved from the sealed graph, `graph_policy=current`, never a rebuild)
- `mode` (`check`, always `--keep-going --tests` for the test closure, without `--tests` for a pure launch)
- `cache` (unit cache lane)
- `diagnostics[]`: `{crate, code, level, file, line, column, message, rendered}`
- `outcome` (`clean`, `broken`, `cancelled`, `unavailable`)
- `progress` events `{crates_done, crates_total, diagnostics_so_far}`

The TS and Rust types are generated from the schema, and the fixtures and census counts are generated too (multi-implementation).

## Behaviour
1. Resolve the closure from the sealed graph. Do not wait for a plan rebuild, and use `affected` for the narrow `-p` list.
2. Run through the repo cargo operation (`repo cargo --store=shared -- check --keep-going --tests -p ...`) with `--message-format=json`. Never call cargo directly. Honour the admission rules: one cargo per lane, memory and disk guards, and no cargo during a flight.
3. Stream progress (crates done of total, diagnostics so far) through the existing progress channel. Cancellation stops the child cargo and returns `cancelled`; a cancelled gate never lets the launch continue.
4. On `broken`, the launch stops before any build step and prints every diagnostic grouped by crate, plus a one-line count. On `clean`, the launch continues and records the receipt with the unit-cache hash, so a launch within the same input hash skips the gate. On `unavailable` (no toolchain, no cache), the gate says so and does not silently pass.
5. A flag `--skip-prelaunch-check` is deliberately absent. The only control is the policy in settings: `off`, `closure` (default), `workspace`. Off is reported in the launch summary.

## Texts (en first, then de, no default language)
Keys added to the dashboard labels catalogue:
- `prelaunch.title`: "Checking before launch" / "Prüfung vor dem Start"
- `prelaunch.progress`: "{done} of {total} crates checked, {errors} errors" / "{done} von {total} Crates geprüft, {errors} Fehler"
- `prelaunch.broken`: "Launch stopped: {errors} errors in {crates} crates" / "Start abgebrochen: {errors} Fehler in {crates} Crates"
- `prelaunch.clean`: "Closure compiles, launching" / "Abhängigkeiten kompilieren, Start läuft"
- `prelaunch.cancelled`: "Check cancelled, nothing launched" / "Prüfung abgebrochen, nichts gestartet"
- `prelaunch.unavailable`: "Check unavailable: {reason}" / "Prüfung nicht verfügbar: {reason}"

## Tests (test-first, language-agnostic)
- JSON fixture with recorded rustc `--message-format=json` streams (clean, 3 errors across 2 crates, warning-only, truncated). The expected `diagnostics[]` and `outcome` are the language-agnostic oracle for the Rust and TS parsers.
- Cross-check with a third-party parser: `cargo_metadata::Message` in the Rust test must yield the same diagnostics as our parser.
- Launch-order law: for a `Launch` with a build process, the gate member comes first, and no process starts when the outcome is `broken` or `cancelled`.
- Cancellation law: cancel mid-stream kills the child and returns `cancelled` within a bounded time.
- en/de catalogue completeness law (every key in both languages).

## Not yet done
Nothing implemented. Implementation waits for the strict VIEW READY line, because it touches 🦑️repo.

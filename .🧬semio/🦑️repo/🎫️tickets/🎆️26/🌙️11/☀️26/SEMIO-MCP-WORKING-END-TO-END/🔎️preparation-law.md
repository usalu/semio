# Preparation Conformance Law

## Result

A conformance law now enforces that every Rust crate whose Nx project has a target with a `🤖️generated` output declares that generator in its `Cargo.toml` as `[package.metadata.semio.preparation]`, with a `script` and `command` matching the target's `repo ./<script> <args>` command. The law passes against the live repo (14 generated targets, 0 offenders) and 6 fixture cases.

Run: `repo test-file -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🧾️crate-preparation/🟦️.ts"` (passed, 2 tests, about 19 s including remote queueing; the live scan itself takes about 6.5 s).

## Offenders found beyond the seven

The scan found five more crates with a generated-output target and no declaration. Each has a `📜️script.ts` registering the exact command, so they were fixed the same way:

| Crate | Target | Declared command |
|---|---|---|
| `🧰️framework/🔨️modules/🎭️actor/📦️packages/🦀️rust` | `typegen` | `["typegen"]` |
| `🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust` | `typegen` | `["typegen"]` |
| `🧰️framework/🔨️modules/🧬️schema/📦️packages/🦀️rust` | `generate` | `["generate"]` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/📦️packages/🦀️rust` | `typegen` | `["typegen"]` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔗️graphql/📦️packages/🦀️rust` | `generate-types` | `["generate-types"]` |

Risk for the coordinator: the graphql `generate-types` target is declared `side-effecting` with `reason: mutates-workspace`, and the shell and graphql outputs sit outside their crate directories (`🐚️shell/🤖️generated` and `🔤️types/🤖️generated`). With the declaration, native component builds will run these generators before reading sources. That is the intended behaviour under the rule, but it adds run time and workspace writes to those builds, so it is worth a check.

## Files changed

- `🧰️framework/🔨️modules/🎭️actor/📦️packages/🦀️rust/Cargo.toml` (declaration added)
- `🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust/Cargo.toml` (declaration added)
- `🧰️framework/🔨️modules/🧬️schema/📦️packages/🦀️rust/Cargo.toml` (declaration added)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/📦️packages/🦀️rust/Cargo.toml` (declaration added)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔗️graphql/📦️packages/🦀️rust/Cargo.toml` (declaration added)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🧾️crate-preparation/🟦️.ts` (new: runner, rule evaluation, live scan)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🧾️crate-preparation/🧫️fixtures/🔣️.json` (new: rule and six expected cases)

No other files were changed. The ticket folder had temporary scan files, which I removed.

## Notes

- The rule is evaluated by `preparationVerdictV1`, which takes the target's `options.command` and `outputs` and a lazy Cargo reader. Verdicts are `ignored`, `pass`, `missing` or `mismatch`. Cargo parsing cross-checks `Bun.TOML` against `@iarna/toml`, as the existing preparation law does.
- The live scan walks the repo, skipping dot-directories, `node_modules` and `target`, and only parses `Cargo.toml` for projects that have a generated target.
- The seven crates named in the brief were confirmed by the scan: each `script` and `command` matches its target.

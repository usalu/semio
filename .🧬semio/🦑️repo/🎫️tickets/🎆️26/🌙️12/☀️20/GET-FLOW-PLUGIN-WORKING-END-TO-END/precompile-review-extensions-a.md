# 🔍️ Precompile review: logic, math, text, list, primitive

Source reading only. No cargo, repo build or test was run, so nothing here is proven by the compiler.
The earlier `ext-*.log` and `check5-extensions.log` runs were killed while waiting for capacity and compiled nothing.

Paths below are relative to `✏️s/🔌️plugins/🌊️flow/🧩️extensions`.

## Fixed

| File | Problem | Fix |
| --- | --- | --- |
| `🧠️logic/🧪️tests/🔬️unit/🦀️.rs` (2 places) | `.as_str()` on a `&str` key; `str_as_str` is unstable on the pinned nightly | Removed the call |
| `📝️text/🧪️tests/🔬️unit/🦀️.rs` (`plain`) | Same | `*key != "$schema"` |
| `🧠️logic/🧪️tests/🔬️extension-guest-standalone/🦀️.rs` | Asserted `payload.extensionId`; the topic payload holds only `manifestJson` | Read the manifest `id` from `manifestJson`, as the other extensions do (would have failed at run time) |

math, list and primitive needed no edits.

## Checked

- Rust sources, unit tests and `Cargo.toml` of the five: no further definite errors found.
- `ext-harness`: regenerating `generate.py` output in memory matches all nine files on disk.
- Operator ids in code, translations and fixtures agree: logic 32, math 77, text 39, list 46, primitive 36.
  math has 13 translation keys that a single-dot literal scan does not see (`math.vector.*` ids and schema ids).

## Core problems (not changed)

- `🧪️tests/🧫️fixtures/🔣️.json` (shared by the extensions) still says `"flowId": "core"` for primitive; primitive registers as `primitive`.
  Primitive's guest test hardcodes `primitive`, so it does not fail there. The extension report lists more core files naming `core` / `core.*`.
- `BudgetedEvalState` has no variadic slotting, default injection or immediate-plan support (from the logic report; behaviour, not compile).
- `🧩️component/🔣️.json` descriptors are stale until a build regenerates them.

## Uncertain

- Trait bounds, borrow checking and type inference are judged by eye only.
- The job-context test methods beyond `host_turn`, `retire_host`, `context` and `retire` were assumed, not looked up.
- A few framework signatures were not opened and are taken from their use: `ChannelSpec::named`, `FieldSpec`, the pack JSON `as_str` / `as_f64` / `as_object`.
- Unused imports in the guest modules (`Fault`, `FaultCode`, `FaultOrigin`) in logic, text and list will warn.
- Whether any test assertion or fixture value holds at run time is unknown.

## Not read

- TypeScript oracle tests, component descriptors, schema JSON.
- Fixture and translation contents beyond the id comparison above and samples.

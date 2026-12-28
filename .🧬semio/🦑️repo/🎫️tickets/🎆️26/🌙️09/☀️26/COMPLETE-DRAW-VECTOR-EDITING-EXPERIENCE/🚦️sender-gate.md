# 🚦️ Sender gate

Replaces the ticket script `before-cut.py` with a part of `repo limits`.

## What exists and is reused
- `repo limits`: source lines, crate source closure (warns from 80 %, so 85 % warns), absent mounted files (`module` rows, inline modules included), lock/manifest rows.
- `🧾️rust-source` tokenizer, `🧭️module-paths` mounts, `🦀️crates` manifest reader.
- Not reused: the `repo land` Rust gate compiles with cargo; `rustReadCratesV1` walks the whole tree (24 s).

## Interface (agreed with a0e30c1bda4ecd438)
`repo limits --gate --language=en|de [--json] <changed or deleted files...>`
Deleted files may be listed. Exit 0 publish, 1 do not publish, 2 usage. JSON: the limits report; a reason is `kind` + `code`, with `file`, `line`, `item`, `status`.
Until the native `repo` binary is rebuilt, call `repo --tool=nx limits --gate ...` (the native owner now hands `--gate` to the TypeScript door).
No publish command calls it: the replica daemon publishes by itself. Today it is the sender's last step; wiring it into the daemon is not built.

## Judging the change (`⚖️judge`)
A finding over its limit refuses only if the change causes it (`new`) or enlarges it (`worsened`); otherwise it is a warning (`inherited`). The base is `--base=<folder>` (former content of each file that had one) or the replica journal at `--since=<time>` (default: 60 minutes ago): the base named by this machine's first publication after it; else the live file if untouched; else the newest published content of any machine (network read, a few seconds).

## New rows, kind `reference` (module `🚧️limits/🔗️references`)
| code | rule |
|---|---|
| `crate-undeclared` | `semio_x::` of a package in the lock, not in the manifest's dependency tables |
| `name-duplicate` | two items of one namespace in one module scope, neither cfg-gated |
| `function-undefined` | a free snake_case call whose name is bound nowhere in the crate (its glob-imported crates and direct workspace dependencies) |
| `function-removed` | a direct dependant calls `semio_x::…::name(` and the changed crate x binds no `name` |

Crates checked: those whose mounted sources hold a changed file, plus direct dependants from the workspace manifests (at most 64; more sets `truncated`).

## Not covered
Method calls (the script's 495-name baseline is not portable), types, signatures, changes only a compiler sees. Rust twin: after the page is up (no cargo now); fixtures are shared JSON.

## Tests
`🧪️tests/⚖️judge`: inherited, worsened and newly caused, for file lines, crate bytes, references, mounts and the journal base.
Fixtures `🧪️tests/🔗️references/🧫️fixtures/🔣️.json` (schema beside), rustc as the oracle (E0433, E0428, E0425).

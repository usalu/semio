# Batch landing of `Z/integration-8-shared` and `Z/integration-8-xlsx` (prepared 2026-12-23, nothing run or applied)

`Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`. **Never run `repo land batch --dry-run` with the live tool: it applies** (`g1-m11-669`, fixed in `Z/fast-claims`). There is no cheap check mode anyway: a dry run runs every gate, including the Rust one. Everything below is read from the stages, the live tree and the gate code.

Command once unblocked (order matters):

```
repo land batch --rebase --lane xlsx Z/integration-8-shared Z/integration-8-xlsx
```

## The stages

| | shared | xlsx |
|---|---|---|
| files | 127 (45 new) | 489 + 1 delete (306 new) |
| size | 2.2 MB | 5.4 MB |
| limits (512 entries, 32 MiB, 256 chars) | within | within (490 of 512) |
| stale bases | 11 | 0 |

## Stage format (done in `T/partition-stage.py`)

- Originals are written as `base/<sha256>`; it accepts path-named or hash-named originals and stops if one is missing.
- Both parts carry `together` with each other, the XLSX part also `after` shared. `together` needs `Z/fast-claims`; until then the live tool refuses both stages as invalid.
- Tested on a copy rebuilt from both integration-8 parts: 127 + 489 files, the real reader takes both, `landRebaseV1` merges 7 of the 11 stale files.

## Blocks today

1. lock-sync fails for every landing until the overlay fix is live (`g1-server-1322`).
2. The integration-8 parts on disk still have path-named originals: run the new partition script after reassembly.
3. typecheck: needs a worker or a free machine (see `fast-claims.md`).

## The 11 stale files (state 00:3x; live keeps moving, repeat on reassembly)

**Line endings first.** The stage and base of `…/🧳️wasm-program-exchange/🦀️.rs` are CRLF, live is now LF: a three-way merge sees the whole file as one conflict. Normalise the staged file and base to LF (live's form); then it merges cleanly. `🧩️action-argument-resolution/🟦️.ts` is CRLF in live and stage alike.

**Merge cleanly (`--rebase` does it)**: `📚️I18n/🟦️.tsx`, `🧾️action-arg-definition/🦀️.rs`, `🧱️app-surface/🦀️.rs`, `📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts`, `📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`, `🔌️plugin/🦀️.rs`, and the wasm exchange after LF. A clean text merge is not a compile: build the merged result.

**Real conflicts:**

| file | live | stage | resolution |
|---|---|---|---|
| `🧰️framework/📦️packages/🦀️rust/🦀️.rs` (lines 24, 149) | adds `FileDropPort` to the `arg_schema` re-export | adds `action_arg_declarations`, `recordable_args` (app_surface) and `ViewHostClock` (view_model) | keep both: different names on adjacent lines; take live's `arg_schema` line and the stage's other two |
| `🏛️ShellHost/⌨️window-scope/🟦️.ts` (109) | `APP_YIELDING_SHELL_CONTROL_IDS` set gains `ui.nav.up` | replaces the set by the record `YIELDING_SHELL_CONTROLS` with `bound`/`owned` | take the stage's record and add `"ui.nav.up": "bound"`; check that nothing in live still imports the old name (`⌨️settings-keybindings` does, and the stage has the new name) |
| `…/🧫️fixtures/⌨️window-scope/🔣️.json` (487) | `yielding` list gains `ui.nav.up` | `yielding` becomes an object | stage's object plus `"ui.nav.up": "bound"` |
| `🖱️shell-actions/🧭️input-funnel/🟦️.ts` (158, changed again at 00:35) | media paste rewritten (`mediaClipboardPortsV1`, `steps.find(… "paste")`) | adds a `route.kind === "markup"` block and records `recordableActionArgs(…)` | take live; drop the stage's `markup` block (the old routing is gone; confirm with the paste laws that live pastes markup); re-apply the stage's `recordableActionArgs` import and its use in `recordEvent` |

## Gates of the batch (one run over the cumulative overlay, bisected only when red)

| gate | runs | note |
|---|---|---|
| lock-sync | yes | refuses today |
| debug-lines | only for staged paths under the area roots | not checked |
| dangling-imports | yes | TS |
| limits | yes | `commands` is at 4041 of 4096 (`integration-8.md`) |
| typecheck | yes | fleet first |
| rust | yes, local, no fleet path | shared touches the framework root crate, plugin, manifest and renderer crates, so the dependent closure is most of the workspace; plus the XLSX workspace with 23 new crates |
| suite-law | only if a suite table or test file is touched: yes (test files staged) | 4 suite files |
| tests | yes, at most 24 (declared first, then affected) | declared candidates: 6 from shared, 2 from xlsx; affected not computed (needs the overlay) |
| bench | no | |

Declared candidates: `🛂️manifest/⌨️shortcuts`, `🧩️action-argument-resolution/🤫️secret-args`, `🧾️app-channel/🕰️host-clock`, renderer `⌨️window-scope`, `ShellHost/🔎️command-bar`, plugin `📃️mounted`, XLSX `🧱️base/🧪️tests`, `🔢️number-format/cases.test.ts`. Rust laws are not part of the tests gate.

No landing lock is held; no live claim is on any staged path (the claim store was read incompletely, so repeat before landing).

## Duration

No honest total: the Rust gate was never measured for this set. Measured on the stopped one-file landing: overlay 127 s; typecheck 645 s without a verdict; the tests gate had not finished 24 files after 80 min under the memory queue. With the old claim reader add two full store reads (about 12 min each); seconds after `Z/fast-claims`.

Order: overlay fix, `Z/fast-claims-1`, `Z/fast-claims`, then rebuild integration-8 against live, `T/partition-stage.py`, then the batch.

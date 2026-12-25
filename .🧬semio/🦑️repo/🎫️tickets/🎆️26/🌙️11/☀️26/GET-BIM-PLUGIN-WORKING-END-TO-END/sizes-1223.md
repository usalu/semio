# 📏️ Sizes of `~/.frz/features1223-r1` after the splits (2026-12-23)

Limits: 262,144 bytes / 32 files / 4,000 lines. Nothing was compiled or tested. Another agent edited editor sources concurrently; figures are of the last run.

## Done

1. `split-tests-1223-after-converge.patch` applied; three rejects resolved by hand (`-bim` testkit features and mirror mounts; the tool-test fixture, keeping the copy's newer `nudge`/`place`, `labels`, hatch fields). The `-fixture` model half now holds the current content.
2. `plan-drawing` (`🗺️plan-linework/🖍️drawing`) taken from live: it compiles the copy's whole `plan_linework` component (with foundations, terrain, drafting, stand-ins). The underlay renderer stays in `plan-linework`.
3. `viewer`: the underlay importer (the library subject the viewer only hosted) is now `-underlay-import` (`🚪️io/📥️import/🖇️underlay`); `-underlay-commands` depends on it instead of `viewer`, `v1` tests too. Six unused viewer dependencies removed.
4. New crates entered in the workspace members and `📜️script.ts`.

Also fixed: `🚪️io/📤️export/🏗️ifc/🏞️site/🦀️.rs` imported the unreachable `io::export::ifc::data` (now from `-modify`); `-commands-core` missing in `-editor-tests` and `-examples-tests`; `-components` missing in `-graph-plan`; `modes/edit` tests moved to `-dispatch-context-tests` (test was 4,007 lines). `mut-any-*`: 1,521 `mutations::<module>` references resolve in the named crate; `export-commands` is a workspace member (no crate or reference named `export-model` needs one).

## Changed crates (bytes / files / lines; "before" is the previous integrity pass)

| Crate | before default | default | before test | test |
| --- | --- | --- | --- | --- |
| `viewer` | 185448 / 12 / 3085 | 108198 / 8 / 1546 | 245201 / 16 / 4125 | 126580 / 11 / 1842 |
| `underlay-import` | — | 77588 / 5 / 1555 | — | 123062 / 6 / 2350 |
| `underlay-commands` | 52417 / 7 / 852 | 52426 / 7 / 852 | 52417 / 7 / 852 | 52426 / 7 / 852 |
| `plan-linework` | 266425 / 32 / 4760 | 178745 / 19 / 3170 | 308648 / 35 / 5472 | 220968 / 22 / 3882 |
| `plan-drawing` | — | 88546 / 14 / 1617 | — | 88546 / 14 / 1617 |
| `dispatch-context` | 231675 / 19 / 3895 | 229434 / 19 / 3860 | 350743 / 33 / 5860 | 234071 / 22 / 3980 |
| `editor-tests` | — | 2820 / 2 / 59 | — | 124484 / 11 / 1794 |
| `fixture` | — | 22655 / 3 / 363 | — | 22655 / 3 / 363 |
| `bim` | 170697 / 8 / 2051 | 169218 / 8 / 2021 | 218428 / 15 / 2794 | 179034 / 10 / 2174 |
| `components` | 216066 / 19 / 3313 | 217790 / 19 / 3337 | 236233 / 23 / 3702 | 237957 / 23 / 3726 |
| `graph-plan` | 63506 / 3 / 1060 | 64503 / 3 / 1075 | 63506 / 3 / 1060 | 64503 / 3 / 1075 |

`viewer` headroom: library 59 % bytes / 61 % lines free, test 52 % / 54 %.

## Over a limit

| Crate | kind | B / F / L |
| --- | --- | --- |
| `incremental-tests` | test | 279918 / 20 / 4465 |

Left to the session that splits it. Within 5 % (test): `coordination` (216693 B, 3911 L), `dispatch-context` (234071 B, 3980 L), `gestures` (245934 B, 3835 L), `move-storey` (219871 B, 3801 L), `plan-linework` (220968 B, 3882 L), `spaces` (221395 B, 3827 L), `tests-5` (244576 B, 3992 L).

## Source-closure check (step 4)

`source-closure-overlay-1223.ts` (the ticket's `source-closure-check.ts` reading the live tree with the copy's BIM plugin laid over it, walking manifests as well as lock files, ticket folders excluded; `repo tools exec --light bun -- <it> <live> <copy>`). It covers component/library builds, not test builds.

```
[closure] semio-hub-bim-component: 1505 packages, 1176 local
[closure] semio-plugin-describe: 855 packages, 570 local
[closure] close semio-framework-replication-history host: 260353 bytes, 16 files, 2856 lines
[closure] close semio-framework-replication-history wasm32: 260353 bytes, 16 files, 2856 lines
[closure] close semio-os-channel host: 235482 bytes, 21 files, 3967 lines
[closure] close semio-os-channel wasm32: 235482 bytes, 21 files, 3967 lines
[closure] close semio-os-store-engine host: 258349 bytes, 12 files, 3481 lines
[closure] close semio-os-store-engine wasm32: 258349 bytes, 12 files, 3485 lines
[closure] close semio-os-store-document host: 252709 bytes, 16 files, 3420 lines
[closure] close semio-os-store-document wasm32: 252709 bytes, 16 files, 3422 lines
[closure] close semio-plugin-window-config host: 259317 bytes, 15 files, 2233 lines
[closure] close semio-plugin-window-config wasm32: 259317 bytes, 15 files, 2233 lines
[closure] close semio-plugin-job host: 253497 bytes, 11 files, 3071 lines
[closure] close semio-plugin-job wasm32: 253497 bytes, 11 files, 3071 lines
[closure] close semio-plugin-decl-views host: 260172 bytes, 27 files, 3327 lines
[closure] close semio-plugin-decl-views wasm32: 260172 bytes, 27 files, 3327 lines
[closure] close semio-plugin-decl-media host: 251578 bytes, 23 files, 3866 lines
[closure] close semio-plugin-decl-media wasm32: 251578 bytes, 23 files, 3866 lines
[closure] over only with every feature semio-plugin-document-media host: 260218 bytes, 13 files, 3506 lines by default
[closure] close semio-plugin-document-media host: 260218 bytes, 13 files, 3506 lines
[closure] over only with every feature semio-plugin-document-media wasm32: 260218 bytes, 13 files, 3506 lines by default
[closure] close semio-plugin-document-media wasm32: 260218 bytes, 13 files, 3506 lines
[closure] close semio-plugin-decl-surface host: 252037 bytes, 10 files, 3546 lines
[closure] close semio-plugin-decl-surface wasm32: 252037 bytes, 10 files, 3546 lines
[closure] close semio-plugin-instance-jobs host: 251647 bytes, 18 files, 2539 lines
[closure] close semio-plugin-instance-jobs wasm32: 251647 bytes, 18 files, 2540 lines
[closure] over only with every feature semio-plugin-runtime-ops host: 236875 bytes, 9 files, 1834 lines by default
[closure] over only with every feature semio-plugin-runtime-ops wasm32: 236875 bytes, 9 files, 1834 lines by default
[closure] close semio-plugin-instance-typed-ops host: 258118 bytes, 14 files, 2569 lines
[closure] close semio-plugin-instance-typed-ops wasm32: 258118 bytes, 14 files, 2569 lines
[closure] close semio-s-artifact-bim-model-dispatch-context host: 229434 bytes, 19 files, 3860 lines
[closure] close semio-s-artifact-bim-model-dispatch-context wasm32: 229434 bytes, 19 files, 3860 lines
[closure] close semio-s-artifact-stdio-xlsx-base-worksheet-edit host: 258544 bytes, 13 files, 2230 lines
[closure] close semio-s-artifact-stdio-xlsx-base-worksheet-edit wasm32: 258544 bytes, 13 files, 2230 lines
[closure] close semio-s-artifact-stdio-xlsx-base-worksheet-foundation host: 249894 bytes, 19 files, 3966 lines
[closure] close semio-s-artifact-stdio-xlsx-base-worksheet-foundation wasm32: 249894 bytes, 19 files, 3966 lines
[closure] close semio-s-artifact-stdio-xlsx-base-retained-store host: 260125 bytes, 22 files, 2470 lines
[closure] close semio-s-artifact-stdio-xlsx-base-retained-store wasm32: 260125 bytes, 22 files, 2470 lines
[closure] close semio-s-artifact-stdio-xlsx-base-retained-inverse host: 253242 bytes, 18 files, 3874 lines
[closure] close semio-s-artifact-stdio-xlsx-base-retained-inverse wasm32: 253242 bytes, 18 files, 3874 lines
[closure] close semio-framework-3d-brep-tessellation host: 199060 bytes, 12 files, 3914 lines
[closure] close semio-framework-3d-brep-tessellation wasm32: 199060 bytes, 12 files, 3914 lines
[closure] close semio-plugin-host-guest-runtime host: 253908 bytes, 14 files, 2632 lines
[closure] close semio-plugin-host-guest-runtime wasm32: 253908 bytes, 14 files, 2632 lines
[closure] 1193 packages, 2404 closures, 0 failure(s)
```

## Integrity (`integrity-1223.ts`)

346 crates, 2487 Rust files. Only `semio-bim-mutation-bridge` (its own workspace, expected) and `incremental-tests` (size) are reported.

## Still open

- `Cargo.lock`, `🌎️hub/Cargo.lock` and `📋️build-owners.json` lack the new crates (`-plan-drawing`, `-underlay-import`, `-fixture`, the four new test crates, and the two noted in `integrity-1223.md`).
- `-dispatch-context` library is at 3,860 of 4,000 lines.

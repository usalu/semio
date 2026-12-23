# Over-limit reactor test targets (2026-12-23)

Limits per target: 262,144 bytes, 32 files, 4,000 active lines. 15 % room means at most 222,822 bytes and 3,400 lines.

| Target | bytes | lines | files |
|---|---|---|---|
| `semio-plugin-reactor-lifecycle` lib | 223,462 | 3,578 | 12 |
| `semio-plugin-reactor-lifecycle` lib-test | 272,294 | 4,673 | 19 |
| `semio-plugin-reactor-turn` lib | 245,501 | 3,284 | 20 |
| `semio-plugin-reactor-turn` lib-test | 281,792 | 3,895 | 30 |

In-source test functions found by name scan: lifecycle 30, turn 28.

## Why moving tests into test crates is not enough

- A library test target contains the whole library. `turn` lib alone is at 93.6 % of the bytes, `lifecycle` lib at 89.5 % of the lines. Neither lib-test can reach 15 % room by moving tests.
- Most tests read private items (`PageSlot`, `pending.slots`, `IssuedPatchAck`, `CommandIngressOwner`, `ControlKey`, `REFUSED_PUBLICATION`, `pool_pump_due`). A test crate would need them public.
- Even the bare limit is out of reach for `lifecycle` without private access: 673 lines must leave, and the lifetime, registry and aggregate tests hold about 400.

## The split (`reactor-split.patch`, 37 files, not live)

Re-cut with `reactor-split.py <clone of the sources>`; every edit asserts its anchor. The script writes the sources, manifests, members, build owners and dependency lock; the Cargo lock comes from `repo cargo -- update --workspace --offline --manifest-path <clone>/Cargo.toml`, run in the checkout.

| Crate | New | Holds | Interface |
|---|---|---|---|
| `semio-plugin-reactor-pending-patches` (`📨️pending/🩹️authority`) | yes | pending patch authority, `NativeCloseKey` | former public items, `NativeCloseKey::bind` |
| `semio-plugin-reactor-result-pages` (`📮️publication/📄️pages`) | yes | the eight page loans | `NativeResultPages` with `drive` |
| `semio-plugin-reactor-command-ingress-turn` | yes | command ingress phase | `drive_command_ingress`, `retained_command_waits_for_maintenance` |
| `semio-plugin-reactor-turn-exchange-output` (`🔄️turn/🔀️exchange-output`) | yes | publication receipts, refused publication, frame and wire effect routing, `plugin_exchange_turn` | the functions the turn and the ingress call |
| `semio-plugin-reactor-turn-limits` | no | gains the executing clock and the quiet slice | unchanged public items |
| `semio-plugin-reactor-lifecycle` | no | gains `native_close_key` | |

Test files stay where they are; only the crate that includes them changes. Nothing is public for a test alone.

| Target | bytes | lines |
|---|---|---|
| lifecycle lib-test | 192,150 (27 % room) | 3,292 (18 %) |
| turn lib-test | 197,419 (25 %) | 2,827 (29 %) |
| largest new target (command ingress lib-test) | 55,608 | 666 |

## Checked without a compile

- `cargo metadata --locked --offline` on the clone: passes, no dependency cycle.
- `rustfmt` parses the changed crate roots.
- Test function names over all reactor targets: 59 before, 59 after, none lost or new.
- TypeScript source readers (eight test files and the issued patch oracle): same failures before and after (17, all present on live).
- Live-reconcile part of the interactivity audit: identical output. The whole audit does not run on live (`payload-source.rs` naming).
- `patch --dry-run` on live: no reject. Longest path: under 256 characters.

## Open for the build window

1. `check` of the eight crates above and every crate that depends on lifecycle or turn (features `artifact-app-testing`, `original-actor-context-testing` are forwarded).
2. Test name lists from the compiled targets, before and after.
3. Watch for unused import warnings and for trait imports the new crate roots may miss.
4. Re-cut if the reactor folders changed, then apply in one go.

## Check copy (`prepare-check-copy.sh`)

- `refusal.patch` is in, before `local-edit-limit`.
- `framework-document-references.patch`: one hunk re-cut on top of the refusal. It now needs the refusal first.
- Stage `c` applies completely on a clone of the live sources.
- Stage `all` stops at `tiles-switch-part-c` since `tiles-switch-part-a.patch` changed at 20:31. The coordinator asks part A's author for a re-cut.

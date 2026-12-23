# Same-base collisions, 2026-12-22

Sources: `clash.py` (6 h window), `.cache/f/held-stale.jsonl`, `.cache/f/boot/stale-holds.json`, store journals and blobs (read only).
Classes: (a) both edits are in live, (b) one edit was missing and merges, (c) contradiction or not cleanly mergeable, (d) generated file.
"Proven" means checked against bytes on disk or in the store. Everything marked "assumed" was not tested.

## Rows

Paths are relative to `🧰️framework/` unless they start with `✏️s/`, `Cargo` or `R/` (`R/` = `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`).
Versions are `base: machine sha, machine sha`.

| Path | Versions | Class | Done | Check |
|---|---|---|---|---|
| `Cargo.toml` (member and exclude lists) | f1dece..: m21, m22; 980fbf5b: m22 9c12d679, m18 03d74e5a; 03d74e5a: m18 bfc03765, m10 c45f831d | d (`repo ./📜️script.ts members --write`) | Member lists restored by m21's 19:18 put (two mcp crates were missing). Not merged by hand. | root `metadata --locked` passes |
| `Cargo.toml` (flow folder row, `exclude-patterns`) | authored by m22, lost by later puts | b | Re-applied 19:21 and again 20:09 after m15's 20:01 put without a base dropped it | membership findings empty, root `metadata --locked` passes |
| `Cargo.lock` | several | excluded by the task | m21 and m22 maintain it | passes |
| `Cargo.lock` (framework workspace) | stale after m22's 19:50 manifest put | d | One entry added (`semio-framework-job-receiving` under `semio-plugin-abi`), generated offline in a private mirror | `update --workspace --offline --locked`: 0 packages |
| `Cargo.toml` (framework workspace) | 6c69e205: m10 97ce881e, m18 fc25a9d7; fc25a9d7: m10 abb7f77d, m18 3c8a01d4 | d | none; live has the superset of both (m21, m15 later) | lock check above |
| `✏️s/…/🪜️move-storey/…/Cargo.toml`, `✏️s/…/🧵️gestures/🧪️tests/🔬️unit/…/Cargo.toml`, `✏️s/…/🖨️raster/…/✏️editor/…/Cargo.toml`, `✏️s/…/📤️export/…/Cargo.toml`, `✏️s/…/🪜️base64/…/Cargo.toml`, dag `🗃️model/…/Cargo.toml` | member vs server | a | none | contained |
| `🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts` | da391127: m15 ae66457b, m18 f2c0df9a | b | merged | typecheck passed |
| `🔨️modules/🎠️kernel/…/🧫️framework-notices/🔣️.json` | 256fabec: m15 865ed04f, m18 a7fbe44b | b | merged | JSON valid, no duplicate codes |
| `🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs` | 85ca0bc8: m18 ec962e1c, m10 6a4d9dfb; later m21 a86629c0 vs m10 32ac6330 | b (twice) | m10's mask modes were first missing; m10's 18:48 put then dropped the banded compositing of m18/m21; merged back | cargo check pending |
| `🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` | 229a42a1: m15 51d1d1b1, m22 35e3e3c7 | b | merged m22's node graph labels | typecheck passed |
| `🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx` | d25e9819: m15 d3ece8cc, m22 fbbd5481 | b | merged the matching types | typecheck passed |
| `…/⚛️react/📦️packages/🟦️typescript/📥️source/🟦️.ts` | 26ac898e: m15 1f96a92e, m21 3a5616f9 | b (same line, additive) | added `SEARCH_LINE_RELEASE_EVENT_V1` to the export line | typecheck passed |
| `R/🏛️ShellHost/⚡️host-effects/🟦️.ts` | fc30500a: m22 21694b9c, m18 09e1a467 | b | merged the artifact request wiring | typecheck passed |
| `R/🏛️ShellHost/🧩️shell-core-state/🟦️.ts` | 18350598: m15 348a96, m18 26e931 | c, decided by the coordinator | one options object `{ detail?, maximumBytes? }`; both callers, the limit text (en, de) and tests | typecheck passed, tests not run |
| `🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx` | f374549c: m10 e0d52aff, m15 f1c4a577 (held) | b | merged double tap | typecheck passed |
| `R/📐️Canvas2dHost/🔶️scene/🟦️.tsx` | f6fd2b11: m10 cd9e6f05, m15 10a26631 | b | merged | typecheck passed |
| `R/📐️Canvas2dHost/🧭️navigation/🟦️.ts` | 61109b06: m10 0f3dc0ae, m15 93d07f6d | b (two lines overlapped, compatible) | hand merge: `canvas2dLayerRecords` with m15's several meta records, space key ignores editable targets | typecheck pending |
| `R/📐️Canvas2dHost/👆️pointer-lane/🟦️.ts` | 39a0dadf: m15 cbdb275e, m10 87282df7 | a (m15 reverted its own change) | none | |
| `R/📐️Canvas2dHost/🟦️.tsx` | 96e49cc6: m10 9a5f1475, m15 9687a7c5 | c | none, see below | |
| `R/🌐️World3dHost/🟦️.tsx` | 691cdedd: m15 09e8432e, m21 939e90ac | a | none | |
| `R/🗣️Interpreter/🧱️node-tree/🟦️.tsx` | 1adf6009: m18 2584064c, m10 b1391edf | a (m10 carried m18's function) | none | |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` | 5a652c66: m15 7fa550df, m10 86b11980 (held) | b | merged five re-exports | cargo check pending |
| store worker `🚀️artifact-bootstrap/🟦️.ts` | 4009d061: m18 bbb96d8f, m10 6d488dab (held) | b | took the merge (equals m10's bytes, m18's lines included) | typecheck passed |
| store worker `♻️artifact-lifecycle`, `📦️atomic-hub-group`, `📮️hub-outbox`, `📮️hub-outbox/🔁️restore` | m18 17:13 vs m10 18:54 and later | c | none, see below | |
| `🔨️modules/🖼️assets/README.md` | 602d9599 (m22, held) and later | a, superseded | none (generator `@semio-tech/assets:build`) | |
| `🔨️modules/🖼️assets/🔣️icons/🔣️shortcodes.json` | 2632fdf5: m15 f30324d1, m22 f2125818 | a, superseded (m22 removed `catalog` on purpose) | none | |
| `🗂️schema-document-index/…` (`wfc.json`, `shooting.json`, `pixels.json`) | several | d (`@semio-tech/dsl-derive-rs:generate-schema-index`) | none; live shards matched the files on disk when checked | |

## Contradictions left open

### Store worker: m18's durable atomic group (machines m18 and m10, no claim)

m18 (17:13) stores a sealed atomic group in the durable outbox. m10 (18:54, continued 19:07 to 19:18) split the same files into new modules, starting from versions without m18's work.
Live is m10's main files plus m18's new modules (`🗄️durable/🔗️binding`, `📄️page`, `🚿️queue`).
Of the lines m18 added, these are nowhere in the worker folder: `📦️atomic-hub-group` 29 of 31, `🔁️restore` 27 of 28, `📮️hub-outbox` 5 of 5, `♻️artifact-lifecycle` 4 of 4.
Recommendation: keep m10's module structure and carry m18's durability into it, once m10 has stopped. m18's bytes and bases are in `~/.local/share/semio/unpublished-edits-2026-12-22/store-worker-m18/`.

### Canvas text editing: m10 and m15

| | m10 `🔤️text-overlay` | m15 `🔤️text-edit` |
|---|---|---|
| Size | 287 lines, plus a test file of 8.9 kB | 120 lines, no test found in the Canvas2dHost tests |
| Scope | caret, selection, pointer and line keys follow the lines the engine paints; affine transform, curved text, length limit, IME, paste and drop refusal | one textarea at an anchor; follows zoom between 12 and 28 px; Enter, Shift+Enter, Escape |
| Contract | schema first: `🖱️ui/🎬️scene/🔤️text-overlay` (JSON schema, TypeScript, Rust, fixtures), published by m20 | own type `{ x, y, text, multiline, name }`, no schema |
| Accessibility | labelled native textarea (invisible), reduced motion honoured, system highlight colour | labelled native textarea (visible), `aria-multiline` |
| State | component and test only on m10's disk, never journaled; imports further modules that the hub does not have | published and in live; no producer of its payload verified |

Both read `meta.textEdit` with different shapes, so they cannot coexist.
Recommendation: m10's overlay, because it has a schema, a second implementation and covers the harder cases; keep m15's zoom clamping and "keep the field inside the drawing" placement as ideas for it. This rests on reading the code, neither was run.
m10's `🌳️outline`, keyboard cursor and context menu key are additive and not part of the choice.
Saved (hash checked): `~/.local/share/semio/unpublished-edits-2026-12-22/canvas2dhost-m10-m15/`.

## Why the hub's disk keeps a version other than the head

Proven from the replica code (`🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`):

- `🔁️replica/⚙️engine/🦀️.rs:666` `hold_stale_puts`: an incoming put is not applied when `ring_holds` (line 681, an older content of the path comes back on an older base) or `stale_writer_holds` (line 682, the base is stale and the head is at most `graceSeconds` = 900 old).
- `🎣️tiers/🦀️.rs:559`, `:571` are those two verdicts; `🎣️tiers/🧬️schema/🔣️.json:1703` sets the 900 s.
- `⚙️engine/🦀️.rs:689` `note_held` writes `.cache/f/held-stale.jsonl` and a `stale-put-held` fault.
- `⚙️engine/🔭️drift/🦀️.rs:41` `release_stale_holds` adopts a held put after `holdReleaseSeconds` (21600, `🎣️tiers/🧬️schema/🔣️.json:1321`) if it is still newer than the manifest head, or at once during a rebaseline (`🔄️engine-refresh/🔬️compare/🦀️.rs:36`).
- Holds are listed in `.cache/f/boot/stale-holds.json`. Any newer put on the path ends the hold. The verdict is per replica, so two machines can keep different bytes.
- On shell-core-state the hub had m15's bytes and held m18's later put as `stale-writer`.

At 20:00 the hub had no holds left, so nothing will be taken over by itself.

Second, different mechanism, not a hold: a put whose base is old but which arrives after the grace time simply wins. That is how m10 and m15 dropped other people's lines (compositing 18:48, root `Cargo.toml` 20:01), and `clash.py` does not list such cases because the bases differ.

## Where people see it

- `.cache/f/held-stale.jsonl` (audit) and the findings in `health.json` (`🔁️replica/🏃️daemon/🩺️report/🦀️.rs:55`).
- `repo replica status` prints kind, origin and count, no path (`🧭️repo-cli/🚦️verbs/🔁️replica-verbs/📋️status/🦀️.rs:84`). The status text points to `repo replica confirm`, which is not the action for a held put.
- The catalogue has an `event.stale-put-held` message with the path (`🔁️replica/⌨️command/🟦️.ts:688`), for whoever follows events.
- Held puts are not in `conflicts.json`; the fleet status record (`🔁️replica/🏮️status/🟦️.ts:9`) carries only backlog and directory modes.

Conclusion: the author whose put is held, and the author whose line is overwritten by a late stale put, are not told.

## Proposed feature: tell both people

Carrier: the conflicts ledger record (`🔁️replica/📣️conflicts/🦀️.rs`). It already has path, loser and winner origin and hash, base and time, and it is published per origin, so both sides can read it.
Add `reason: "held" | "outvoted"` and `takeoverAtMs` (empty when nothing happens by itself). Record it at `note_held` and when a put wins over a head its base does not contain.
Both machines show it at once (notification, `repo replica status`, fleet status), schema first:

- en: `{path}: {loser} and {winner} changed this file from the same base. {winner}'s version is on disk. {loser}'s version is held and will replace it on {time} unless someone merges them.`
- de: `{path}: {loser} und {winner} haben diese Datei vom selben Stand aus geändert. Die Version von {winner} liegt auf der Platte. Die Version von {loser} wird zurückgehalten und ersetzt sie am {time}, wenn niemand beide zusammenführt.`
- outvoted, en: `{path}: {winner} overwrote changes of {loser} without building on them. Both versions are kept.`
- outvoted, de: `{path}: {winner} hat Änderungen von {loser} überschrieben, ohne darauf aufzubauen. Beide Versionen sind aufbewahrt.`

## Further observations

- m10 has files that were never journaled (Canvas2dHost outline, text overlay, cursors, keyboard cursor). Why is not investigated.
- Assumed, not tested: `🧩️compositing/🔲️tiles/🦀️.rs` `cull` skips the `End` of a group that drew nothing in a tile, so an empty mask group may not clear the backdrop alpha there.
- 136 of 730 crate archives of the framework lock are missing in the hub's shared registry `.cache/b/r/m/cargo/home/registry/cache`; none of the 709 of the root lock. Workers: unknown, the mesh listing refuses that folder as protected.
  `repo cargo` fetches missing archives itself before an offline child (`🏃️process/🦀️cargo/🛤️native/🔒️lock/📥️registry/🦀️.rs:63-90`, `cargo fetch --locked`); it failed tonight because the lock was stale then. The dependency step's cargo `sync` operation is the same `fetch --locked` (`📦️dependencies/🔌️managers/🦀️cargo/🔣️.json`). That it fills the same directory is assumed. Nothing was downloaded.

## Checks

(filled at the end)

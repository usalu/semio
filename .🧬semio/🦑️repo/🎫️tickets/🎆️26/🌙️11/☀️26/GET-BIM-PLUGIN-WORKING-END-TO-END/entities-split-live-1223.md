# 🧱️ `entities` / `entities-core` split on the live tree

Made from live sources (copies in `~/.frz/entities-split/{a,b}`). The live tree was not edited. Nothing was compiled, no test ran.

## Patches (`patch -p1`, repository root)

| Patch | When | Content |
| --- | --- | --- |
| `entities-split-live-1223.patch` | now, on live | 9 files: new `entities-core` crate (`🧩️entities/🧱️core`), shared `🪄️macros`, rewired `entities`, workspace member, both package manifests, `📜️script.ts` |
| `entities-split-after-1223e.patch` | after the split and the five `converge-1223e-*` patches | 4 files: the three failed or misplaced converge hunks |

`--dry-run` of the split patch on a fresh clone: clean.

## Split

- `entities` keeps `field-tables`, `entity-table`, `project-and-lookup` and re-exports `entities-core`; consumers are unchanged.
- `entities-core` mounts `rename_element` and the 19 domain modules. No domain source file changed.
- `entities-core` dependencies are those of `entities` without six BIM crates its sources never name (`diff`, `modify`, `mut-any-17`, `-178`, `-5`, `-79`).

## Converge on top of the split

| Patch | Result | Fixed by the follow-up |
| --- | --- | --- |
| 0, 1, 2 | apply | - |
| 3 | applies, but says `No such line 147 in input file, ignoring` and mounts `underlays` in `entities` | mount moved to `🧱️core/🦀️.rs` |
| 4 | 2 hunks rejected: `testkit` line of `📦️packages/🦀️rust/Cargo.toml`, package list line of `📜️script.ts` | both merged (`mut-any-193/testkit`; `graph-plan`, `mut-any-193`, `underlay-commands`, `underlay-kit`) |

Delete the two `.rej` files after applying the follow-up (and any `.orig`). `git apply` would refuse patch 4 as a whole: use `patch -p1`.

## Sizes (closure reader; limits 262,144 B, 32 files, 4000 lines; lib and test equal)

| State | `entities` B / files / lines | `entities-core` B / files / lines |
| --- | --- | --- |
| live today | 259,973 / 24 / 3,422 | - |
| live + split | 76,753 / 6 / 780 | 189,359 / 22 / 2,742 |
| split + converge, without follow-up | 82,382 / 7 / 866 | 189,359 / 22 / 2,742 |
| split + converge + follow-up | 76,778 / 6 / 781 | 194,966 / 23 / 2,827 |

## Static checks (split, and split + converge + follow-up)

No normal-dependency cycle; path dependencies point at the named package; `testkit` features name declared dependencies; workspace members exist; every `semio_*::` path in the two crates is a declared dependency.

## Open

- Compile and test.
- Cargo locks (BIM workspace, `✏️s`, `🌎️hub`) need `semio-s-artifact-bim-model-entities-core`; none is in the patches.
- `converge-1223e.md` lists further lock entries.

## Superseded

`entities-split-after-1223e.patch` is folded into `converge-1223e-3-editor` and `-4-manifests`: do not apply it. Apply order and lock list: `converge-1223e.md`.

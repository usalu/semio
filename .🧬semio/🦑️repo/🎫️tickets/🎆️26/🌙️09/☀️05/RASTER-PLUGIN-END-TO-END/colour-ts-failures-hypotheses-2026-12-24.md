# The seven vitest failures and the type errors: by reading (raster-colour, 2026-12-24)

Sources: the helper agent's vitest run and `tsc` output of 06:59–07:15 (r6 copy), my later bun run, `/private/tmp/l3` as of now. Nothing was rerun.

## Seven vitest cases: wrong runner, no source change
| Cases | File | Why |
|---|---|---|
| 3 `box of … aligned …` | `Paint2dHost/🔤️text-editor/🧪️tests` | `Bun.stringWidth`: a `bun:test` file picked up by vitest |
| 4 ownership (`complete owned suite`, 3 `missing …`) | `Paint2dHost/✍️editing/🧪️tests/🧭️ownership` | `bun:test` and `Bun.spawn` under vitest |

Under bun the text-editor file passed and ownership was 3 of 4. The fourth (`complete owned suite`, also on l1) spawns `📜️script.ts`, which calls `receiveScriptProcessInvocation`: without the parent envelope that `repo` issues it throws. Hypothesis: it passes when run as `repo test-file <that file>`; if not, the test has to lend an envelope. The three negative cases pass either way, which also means they would not notice this.

## Type errors
| Error | Why | State |
|---|---|---|
| `symmetry`/`autoSelect` missing, `🪞️symmetry` not found, `copy`/`index` implicit any | the checked copy resolved `@semio-tech/*` to the live checkout, which lacks them (live 0, l3 has both) | l3 now has its own `node_modules` links: expected gone |
| `TS1294` in `🔁️resample/🟦️.ts` (3) | constructor parameter properties under the root `erasableSyntaxOnly`; live has the same | fixed in `l3-type-errors.patch` |
| `TS2769` in raster config tests (lines 17, 90) | `toEqual` with JSON-imported strings against the union types | fixed in `l3-type-errors.patch` (casts) |
| `Buffer`, `ImportMeta.dirname` | the ad-hoc project lacked node/bun types | not a source error |
| Rust: `view-turn` `if`/`else` types, private `PrefixTable` (l3 round 2) | — | both already fixed in l3 |

`l3-type-errors.patch` (two files) dry-runs clean on l3; not type-checked.

## The slot, in order (from `/private/tmp/l3`)
1. `patch -p1 < <ticket>/l3-type-errors.patch`
2. `repo test-file` on the text-editor test and the ownership test.
3. `tsc` on the renderer-react project with `--max-old-space-size` of at least 4 GB (2.5 GB ran out); first check that `@semio-tech/*` resolves inside l3.

Still unrun from before, unrelated to these: 7 bun files and 6 `Paint2dHost` vitest files above 300 MB.

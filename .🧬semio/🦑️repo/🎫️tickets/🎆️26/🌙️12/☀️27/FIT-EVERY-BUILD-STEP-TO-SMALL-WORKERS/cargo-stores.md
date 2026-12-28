# 🗄️ The Rust build store the collector misses on the hub (stage `~/.local/share/semio/cargo-stores-stage`)

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. Read = from source, files or logs; guessed is marked.

## 1. Who chooses the store

- `repo cargo` (Rust): `L/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` `with_compiler_custody` (l. 420) takes `with_mounted_compiler_partition` of `.cache/b` (`📥️opening/🏪️store/🔒️custody/request.rs` l. 329; it reads `l/image.json` and `r/image.json`). Refused with a listed reason, it falls back to the plain store `.cache/b/r/m` (`🛟️native-fallback/🦀️.rs`; `Launch::begin` l. 462). No Rust file mentions the funded lane.
- Collector (TypeScript): `L/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` `cacheCargoImageV1` (live l. 262) takes the `unit-cache` area of the ledger, which on macOS is `funded` in `darwinCompilerParent`: `~/.l/3f08/x/p-16c1dec9`.
- So on macOS the collector always works on the funded lane, whatever `repo cargo` used.

## 2. Why "unavailable"

- Read: `.cache/b/r` holds only `m`; there is no `image.json` (`.cache/b/l` has one). The custody therefore refuses with `store-Unavailable:compiler-partition-receipt`, a listed reason (schema `🛟️native-fallback/🧬️schema/🔣️.json`, `absentReasons`). The reason string itself is not printed; this is inferred from the code and the folder.
- The funded lane does not help: it is the script tools' lane (`substrate/🌱️birth/🛠️setup.ts` `provisionDarwinCompilerSubstrateV1` funds it when the original partition cannot serve), and the Rust custody does not know it.
- Fault (a gap between the two implementations), not a user setting. `holds.json` `native` is a grant hold on native binaries, not on this.
- Guessed: `.cache/b/r` was removed by the emergency tier before 25 December 22:16 (folder time), as on g1-m08.

## 3. The lanes (`.cache/b/r/m/u/l`, 11:25; budget 24 GiB)

| Lane | last used | `lane.size` GiB |
| --- | --- | --- |
| pd5b75 | 0.1 h | 1.85 |
| pbbb34 | 0.2 h | 0.34 |
| p3c73f | 0.8 h | 2.60 |
| p18bda | 6.8 h | 4.50 |
| p10e06 | 6.9 h | 3.69 |
| p230ef | 6.9 h | 2.18 |
| p8c786 | 11.3 h | 7.16 |
| p9009c | 15.2 h | 5.67 |
| peab95 | 22.9 h | 1.62 |
| p166f1 | 24.6 h | 0.10 |

- **Today:** nothing, wrong folder.
- **If the collector were only pointed at this folder:** its need comes from the free space of the whole host volume (971 GB, 35 GiB free; below the 87.5 % mark), about 200 GB, and the native stage also drops any unretained lane idle over 24 h (`🗑️unit-hashes/🌊️watch/🦀️.rs` l. 110-120). Every idle lane would go; only claimed, held or compiling ones stay.
- **With the stage's budget rule:** 29.7 GiB in lanes, 5.7 GiB over: p166f1, peab95 and p9009c go (7.4 GiB). `lane.size` counts file sizes, so clones count twice; by allocated bytes (18.6 GB, coordinator) nothing would be over.
- **The 11:09 file times:** all `lane.size` files carry `measuredMs` 11:03:55, one pass of the script-side `listLanesV1` (it rewrites every size file, which changes the lane folder time). Which command ran it I could not tell. It does **not** make lanes look used: recency is `usedMs` and the time of `lane.json`.

## 4. `p-16c1dec9` (read only)

Mounted, no open file (`lsof`), 2.0 GiB used of 12 GiB. Newest content 18 to 25 December; only `u/fill.jsonl` and `fixed.dmg` changed today 10:34, which is what a collection's fill sample writes. It is still the registered funded lane, so a script-side compile would adopt it. No compile is seen using it since about 22 December.

## The stage

- `🧹️gc/🗄️stores`: one resolver (`resolveCargoStoresV1`): funded image, partition image, plain store (only without a partition receipt). Images keep their rules. The plain store frees only what its lanes exceed the budget by, and **skips the native stage**, which would read the host volume.
- A store a compiler runs in loses nothing. Held and claimed lanes are protected by the existing lane removal.
- Rust twin `native_fallback::stores` with the shared fixture. It decides nothing at run time yet; any use takes effect only with the next native binary. The native `watch::plan` still reads the volume: a bound mode there is the follow-up that would let the plain store get the native maintenance (stale hashes, temporaries).
- Base: `overlay-collector-stage` for `⌨️command/🟦️.ts`, live for the rest. `native-lanes-stage` holds `🛤️session/🦀️.rs`, which is not touched.
- Run: nothing. Python oracle agrees; TypeScript transpiles; the Rust file parses.

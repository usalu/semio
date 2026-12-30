# Memory of the replica daemon: probe (not compiled) and estimate

## Finding first
In `S/tree`, the copy's `machine_local` (`🚧️boundary/🛂️policy/🦀️.rs` ~77) covers `.git`, and `load_state` drops machine-local rows. The live tree has no such filter. So **slice 2 alone removes the 691 k loose-object delete rows** on the first load and save; the expiry then has about 82 k delete rows left to remove. Read from code, not run.

## The probe
`S` = `/private/tmp/claude-501/s/571118119844/scratchpad`. Files (not in any tree, scratch is not durable): `S/memory/probe/{Cargo.toml,main.rs,Cargo.lock,*.in}`, `S/memory/run.sh`, `S/memory/shape.py`, `S/memory/shape.json`.

```
sh /private/tmp/claude-501/s/571118119844/scratchpad/memory/run.sh
```

- **Not compiled.** `rustfmt --check` parses it; types were checked by reading. The copied lock file and `--offline` are untested; a `[patch]` of the root manifest would not apply to this stand-alone crate.
- `make` writes the state with the engine's own `Snapshot::write`, fixed seed: 516,141 live rows, 82,138 tree deletes, 691,271 loose-object deletes (1,289,550). Loose objects are written under `gitx/objects/` so that this tree's filter does not drop them.
- Three states: `all`, `nogit` (what slice 2 leaves), `expired` (no delete rows).
- `load` calls `load_state` and prints bytes, allocations (counting allocator) and resident memory; peak during the load; then the derived copies of the daemon rebuilt **in shape** (digest terms, proof verdicts, file scan order, not the daemon's own code); then drops one structure at a time.
- `all` needs about 2.5 GB. Disk: three checkpoints of roughly 150 to 300 MB and the build.

Path shape, measured from names only in the live tree (`shape.py`; `.git`, `.cache`, `node_modules`, `target`, `dist`, `build`, `.venv`, `secrets`, `.env*` skipped): 415,958 files, path bytes mean 157, median 149, p90 219, max 365.

## Estimate from field sizes (all **estimated**, 64-bit, no measurement)
Assumed: path about 176 B on the heap for tree paths, 64 B for loose objects; hlc string 32 B; sha256 as hex 64 B; `Entry` 64 B; `Known` 96 B.

| Structure | Holds | Estimate |
|---|---|---|
| `Replica.files` `BTreeMap<String, Known>` | 1.29 M: nodes about 220 MB, paths 150, hlc 41, hashes 33 | 0.45 GB |
| `Replica.manifest` `HashMap<String, Entry>` | 2^21 slots of 89 B = 187 MB, the same strings again | 0.41 GB |
| `ManifestDigest.terms` | 516 k live: table 110 MB, path 91, hash 33 | 0.24 GB |
| Proof verdicts `HashMap<String, bool>` | live paths again | 0.13 GB |
| **Sum** | | **1.2 GB** |
| Transient: known-file scan (held while a pass runs) | paths, times, order | 0.2 GB |
| Transient: state save | a clone of all rows | 0.4 GB |

Measured by the earlier look: 2.5 GB footprint, 3.3 GB peak, 14.65 M allocations, 1.63 GB to load the state alone. The four tables explain about half the footprint and about 6 of the 11 allocations per path. The rest is **not attributed**: candidates are `bases`, `dropped`, `lineage`, rings, the watcher queue with sync off, and freed memory of the transient copies that the allocator keeps. The probe will tell table bytes from allocator overhead.

## Reductions worth most (estimated)
1. **One row table instead of two** (`files` and `manifest` with one interned path, hlc and a 32-byte hash; the manifest holds only rows that differ): about 0.5 to 0.6 GB, and most of the allocations.
2. **No delete rows from machine-local paths, and expiry for the rest**: 691 k rows come with slice 2 (about 0.3 GB across both maps, less than their share because the paths are short); expiry of the other 82 k about 0.06 GB.
3. **No second path and hash in the digest and the verdicts** (a flag and the 32-byte term on the row): about 0.35 GB.

Then: read the columnar `state.ckp` in place; save the log instead of cloning every row.

## Start of the new store, and growth (added after turn 5)
The new store root is seeded from one tree, so the 773 k old delete rows do not come along. **All figures below are estimated** from the field sizes above; nothing was measured or run.

**At the start, no delete rows.** Row count is taken from the old state's live rows (measured, `../../state-checkpoint.md`: 516 k, of them 23 k loose Git objects and 108 k Git index links). The seed tree was not counted.

| Live rows | `files` | `manifest` | digest | verdicts | Sum of the four tables |
|---|---|---|---|---|---|
| 516 k (as today) | 0.23 GB | 0.23 GB | 0.24 GB | 0.13 GB | **0.83 GB** |
| 384 k (without `.git` and `.cache/f/index`) | 0.17 | 0.17 | 0.18 | 0.10 | **0.62 GB** |

The four tables explained about half of the measured 2.5 GB. If the unexplained part shrinks in proportion, the footprint would be about 1.3 to 1.7 GB; if it does not depend on rows, it stays higher. The probe (`expired` state) is what settles this.

**Growth.** A delete row of a tree path costs about 0.7 KB across `files` and `manifest` (about 0.5 KB for a short path), so **100,000 deletions add about 70 MB**. **The rate is not recorded:** no note searched here gives deletions per hour or day from the real journals, and the real store was not read. The state holds 82 k tree deletes and 691 k loose-object deletes, but the time they cover is not recorded either, so no rate follows. To measure it: count `delete` events per hour in the journals of the new store after a day, or delete rows in two states a day apart.

# Repeated install: what is rebuilt, and a way under five minutes

Sources: `🗑️generated/install-1.log` (run of 22 Dec, 14:19 to 14:42; times are from its 10 s heartbeat, so about ±10 s), a read-only scan of the compiler lanes under `~/.l/3f08/x/*/m/u/l/`, short answers of a4e16 and aff713. Nothing was changed or built for this note.

## 1. Does the next attempt reuse the compiled output?

| Next attempt | Reused? |
| --- | --- |
| tree unchanged | yes as far as the code says: same digest, same root `c/<digest>/`, `rootChanged` is false, fingerprints stay. Needs the same lane. Not measured. |
| any captured file changed (also a TypeScript file, as today) | no: 608 of 608 local units are compiled again; third-party units stay |

Why: in lane `qb08b8a`, 597 of 608 local units record **absolute** paths of their sources in their dependency records. Every crate keeps its source outside its package directory (`📦️packages/🦀️rust/Cargo.toml` with `path = "../../🦀️.rs"`), so Cargo cannot store the path relative to the package. Each capture has a new root, the old one is removed, every recorded file is "missing", and `🪞️copy-freshness` (rightly) removes the fingerprints. Content checksums (`checksum-freshness = true`) never get a chance to apply. Other causes are small: 4 units with a relative `rerun-if-changed` (reach 37), `env!("CARGO_MANIFEST_DIR")` in launcher-workspaces (reach 55), 1 precalculated (reach 5).

## Can a failed later step be repeated alone?

No. Verification, staging, release record and sharing run in the same process after the build and keep no resume point. A second attempt goes through capture, preparation and Cargo again. With an unchanged tree Cargo should do nothing; with a repaired script the tree has changed and all local units are rebuilt. So today's kind of failure costs the full run twice.

## 2. Where the time goes (run of 14:19)

| Step | Time | Needed when almost nothing changed? |
| --- | --- | --- |
| 7 sealed TypeScript snapshots before the command | 11 to 18 s each, about 105 s; 1 to 41 new files each of about 5000 | no: one walk for all entries |
| source capture: 191,328 files, 1,821 MiB, 4 observations | 365 s | copy and seal of unchanged files: no |
| removal of 3 old captures, inside the capture | seen at 70, 150, 200 s; own time not measured | not before publishing |
| planning, source admission of 609 units, unit graph | about 110 s | admission of unchanged sources: no |
| `cargo check` of the frozen cut and release build | about 780 s | only changed crates and their dependents |
| TypeScript steps after the build | a few seconds until today's failure | yes |

## Plan, largest gain first

1. **One build root per lane that does not change.** The capture stays the immutable `c/<digest>/`. The build runs in a stable directory that is brought up to the capture by copying (clonefile where the volume has it) only files whose digest differs and deleting removed ones. Paths and contents of unchanged crates stay, so checksum freshness keeps them; `copy-freshness` sees an unchanged root and stays as the guard. Expected: the compile drops from about 13 min to the changed crates and their dependents. Owner of the files: the native-build/capture code, not the flight.
2. **One fixed lane for installs**, so a retry finds what the last attempt built. To verify first: which value selects the lane (four lanes of 0.65 to 1.3 GB exist).
3. **Fail before compiling**: the TypeScript undefined-name check aff713 prepares. It takes minutes on a cold run, so run it beside the capture and cache it by content, else it eats the budget.
4. **Capture only the difference.** a4e16's native walk takes 3.4 to 4.5 s where TypeScript takes 14 to 17 s; its patch does not touch the install's capture to `c/<digest>/` and removes none of the 365 s. With step 1 the same per-file digests give the incremental capture. Also check whether all 191,328 files are inputs of the install; not examined here.
5. One promotion pass for the seven snapshots; remove old captures after publishing; reuse the admission of unchanged units by content.
6. Verification: aff713's `chain.patch` makes the check of an existing generation cheap (20,012 files: 319 ms native, 15 s TypeScript); it makes no step repeatable.

## Budget for few changes (targets, not measurements)

Capture 30 s, snapshots 20 s, admission 45 s, check and build of a few leaf crates 120 s, staging and publishing 45 s: about 4.5 min. A change in a base crate cannot meet this: `value-derive` reaches 316 units, `trace` 279. For those the only lever is fewer dependents.

## Open

- The unit cache (`m/u`) evidently did not serve the rebuild across roots; its key was not examined.
- No proof yet by experiment: build twice from one stable root with one changed leaf file and count the compiled units. That is the first step of item 1.

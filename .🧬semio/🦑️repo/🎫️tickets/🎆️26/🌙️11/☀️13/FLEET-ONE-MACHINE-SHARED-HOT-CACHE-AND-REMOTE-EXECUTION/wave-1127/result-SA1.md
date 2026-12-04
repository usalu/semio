ready to land: /Users/ueli/semio-wave-sp/1203/SA1/stage

# SA1: scoped Cargo source-admission preflight (12/03)

Queued after `U1c,U3,K1,U6,N4b,N3` (U6 shares the process texts catalog, N4b the cargo launcher, N3 the operations catalog and help snapshots; land with `--rebase`).

## What it does
- `repo limits cargo-selection <package>... [--target=] [--features=] [--profile=prototype|release] [--changed=a,b] [--json]` launches the repository Cargo ingress in a new `preflight` kind (`repo cargo ... -- preflight -p ...`, schema `🚪️launcher/🧬️schema`, new optional `Request.preflight`). It plans the locked unit graph with the build's own store and environment, never compiles and books no compiler capacity.
- One pass, every refusal: per unit files, bytes, active lines, headroom (negative when over), bytes living outside the crate folder (`#[path]` modules of sibling folders), largest files, generated build-script outputs as deferred, `changed` marker. Same scanner (`readRustSourceClosureV1`), same boundary resolver and comparison as the build admission (`🎟️admission/🔭️preflight`, schema + en/de texts).
- Real build path: `admitCargoSourceBoundariesReportedV1` replaces the admission call in the repository Cargo launcher (before the compiler attempt takes capacity) and in the native build driver (`plan:sources`). When the admission refuses and two or more crates are over, the refusal `process.source.boundaries-exceeded` names all of them with files, bytes and headroom; a single refusal stays unchanged.
- `actualCargoSourceAdmissionPortV1` accepts an absent storage reservation (read-only preflight).
- Limits check (TS `limitsRunV1`, used by `repo limits` when the native handler hands over, and wired in the command): a changed file in a sibling folder selects the crate that mounts it with `#[path]` (`limitsMountOwnersV1`); the land gate and watcher do not pay for the scan. The native Rust handler returns control to TS for `cargo-selection` (one match arm).
- Catalog: flags `--target --features --profile --changed` for `limits`, synopsis, example, note (en/de); help snapshots regenerated from the renderer; scoping `noteCount` 57 to 58.

## Proof (bun tests in a land overlay at nice 10; independent Python oracle)
- Fixture reproduces the GIS Hub case exactly: 11 files, 266,077 bytes, 53,863 bytes outside the crate folder, headroom -3,933 against 262,144; and the Process case: 9 files, 262,502 bytes, headroom -358. Python walker (`🐍️oracle.py`) gives the same files/bytes/outside counts; the real `admitCargoSourceBoundariesV1` refuses with the same files. The real cuts were not retrievable (seals gone), hence the fixtures.
- Two crates over plus one within: one report names both; the build refusal aggregates them and keeps the single refusal for one crate.
- Mounted-owner test: change to `shared/large.rs` selects crate `hub` and yields the Python-summed bytes; without the port nothing is selected.
- Tests: preflight 5/5, cargo-selection+mounted 3/3, limits 22/22, operations catalog and help 16/16. Launcher tests 9 pass / 4 fail identical to live; admission tests 2 fail identical to live (env). Stage typecheck: only 3 pre-existing errors (component-pass line 587, limits probes tests).

## Not done / limits
- The verb was not run end to end against a real checkout: the repository launcher needs the authentic enforcing store, available only after landing.
- Native Rust `repo limits <path>` still measures active lines only (no files/bytes rows, no `#[path]` owner selection); porting files/bytes and mount owners to `🚧️limits/🦀️crates/🦀️.rs` is the follow-up (not compiled here).

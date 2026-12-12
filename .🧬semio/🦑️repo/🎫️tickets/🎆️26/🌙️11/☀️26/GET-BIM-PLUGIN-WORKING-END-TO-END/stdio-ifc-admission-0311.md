# Stdio IFC admission at 03:11 UTC

The live Stdio composition run `20261210T022305722Z-87094-g4r2ip` reached the exact combined `semio-s-artifact-stdio-ifc` crate that previously stopped on parent memory. At this point the actual Cargo transcript contained 721 distinct artifacts, including the IFC2x3, IFC4 and IFC4x3 libraries. No compiler error or composition test verdict had appeared.

The compiler broker logged a 4,054 MiB advisory unit forecast against the inherited 2,304 MiB grant. It requested 1,750 MiB additional capacity and stated a 15-minute bound. Capacity status confirmed an actual live `cargo-growth` request `a665a071d8454c7842e951` owned by PID 16814. The parent run subsequently published its continued wait, which establishes that the request was registered and associated rather than immediately refused. The forecast is not a measured compiler peak. The aggregate has not yet emitted its artifact.

The independent process sample `20261210T031121447Z-34485-96hbzi` reported normal and enforced memory pressure with 154 MiB of immediately schedulable room, so the queued request cannot safely start from that sample. One growth log momentarily displayed the browser capture as running. Its own log and process ancestry showed no admitted Bun child at 03:12 UTC (`20261210T031245739Z-61710-rpmhxq`), so browser capture remains queued. Its exact source watcher and the Stdio completed-run verifier are live. Read-only run `20261210T030853540Z-85534-1se2fn` rehashed all 27 current pins without drift and observed 22 GiB physical host storage free. The registered worker test and native House replacement remain open. No live grant, limit or process was changed in this check. 

## Forecast source scope

The aggregate's current Rust source root is a 1,067-byte facade and includes one 12,135-byte schema data file. It depends on two independent crates and declares no Rust catalog or standard submodules. The estimator recursively counts Rust source below the parent directory of the root. The current directory contains 648 Rust files and 85,966 newline-counted lines, including separately compiled standards and tests. The cold estimate at that directory size is `(644245094 + 41943040 × 85.966) / 1048576 = 4053.04 MiB`. Its ceiling equals the exact 4,054 MiB forecast. This identifies an overbroad estimator input and is not an observed resident memory figure for the aggregate.

Because the active Cargo invocation may already hold the original source path, its source remains intact. A replacement can give the small facade its own Rust source directory, with its shared schema reference preserved, then exercise the same full composition suite. The general estimator should use verified unit source ownership and exact inputs before granting memory credit, with a conservative fallback when evidence is incomplete.

## Scoped source layout correction

The [candidate patch](ifc-aggregate-root-relocation-candidate.patch) moves the 22-line Rust facade under its existing package and updates only the library path and the relative schema inclusion. It preserves the package, API, and schema bytes. The independent Python fixture check `20261210T031410459Z-89423-u8wpka` validated the exact source identities and reduced the cold forecast from 4,054 MiB to 616 MiB under the same policy. Neither is an observed peak. No new dependency or runtime service is added. The candidate remains staged while the actual Cargo invocation owns the old path.

At 03:17 UTC the registered 1,750 MiB request was still live after 420 seconds. The browser source capture, focused worker test and native House replacement remained at admission. The actual live source has not been moved.

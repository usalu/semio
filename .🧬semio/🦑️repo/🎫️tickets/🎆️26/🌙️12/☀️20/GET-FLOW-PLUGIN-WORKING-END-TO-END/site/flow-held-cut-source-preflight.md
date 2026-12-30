# Flow held-cut source preflight

Read-only source-path scan of `/Users/ueli/.l/3f08/c/ee8943532085`, using the managed `readRustSourceClosureV1` with normalized release cfg `target_arch=wasm32`, `target_os=wasi`, `target_env=p2`, `target_family=wasm`, and `target_pointer_width=32`. No optional Cargo features were supplied. The reader implementation came from the live workspace; the observed source bytes came from the held cut. No compiler, snapshot capture or cache operation was started.

No unresolved authored module path was found in the nine extension component entrypoints, their non-test authored package roots, or the four Flow Hub composition package roots (20261228T073142446Z-78823-vm5ox3), nor in 14 non-test Flow artifact package roots (20261228T073158652Z-80000-96hpdh). This does not cover transitive package roots outside those directories, generated macro inputs, Rust name/type resolution or feature sets not supplied to the reader. Root separately checked the held lock dependency closures; that result is distinct from this path scan.

The closest scanned source-budget observations, ranked by headroom below 262,144 bytes, are:

1. `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🦀️.rs`: 13 files, 260,145 bytes, 1,999 bytes remaining. Its manifest declares only a `testkit` feature and no default feature.
2. `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🥽️mesh/🦀️.rs`: 9 files, 252,095 bytes, 10,049 bytes remaining.
3. `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/📦️packages/🦀️rust/🦀️.rs`: 17 files, 213,981 bytes, 48,163 bytes remaining.
4. `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/📦️packages/🦀️rust/🦀️.rs`: 14 files, 209,822 bytes, 52,322 bytes remaining.

These are margins, not detected overflows. They do not prove a future live cut will fit or that the actual release compiler will accept the selected crates.

## Recaptured cut at 07:59 UTC

The same normalized source reader found no missing source path or size overflow across 59 selected entrypoints on `65a7971526aa`. The selection covers the extension manifests, Flow/Note Hub composition manifests and authored Flow/Note artifact manifests, excluding test folders. The scan uses each declared library path, or the declared binary path if the manifest has no library. This matters for the binary-only `note-oracle-codec`, whose actual declared source exists. The nearest budget remains the Flow editor at 260,145 bytes, and Note v1 is 216,489 bytes. These are source closure checks, without optional feature combinations or Rust compilation (`20261228T075923550Z-62334-sz35ns`).


### Local dependency feature declaration scan

Run 20261228T075922205Z-62139-2xl7r8 inspected immutable cut 65a7971526aa under 🌎️hub/🧩️compositions, ✏️s/🔌️plugins/🌊️flow (including its 🧩️extensions subtree), and ✏️s/🔌️plugins/🗒️note. It checked 237 explicitly requested feature names on resolvable local path dependencies, including target-specific dependency tables and eligible implicit optional-dependency features. No missing feature was reported. This is not a full Cargo resolution: workspace-inherited feature additions, transitive framework manifests and registry dependencies were not exhaustively checked; unresolved local paths were skipped. No compiler was run.

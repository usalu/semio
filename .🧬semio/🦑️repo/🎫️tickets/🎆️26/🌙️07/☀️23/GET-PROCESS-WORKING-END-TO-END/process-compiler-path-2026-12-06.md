# Process component compiler path preflight

The normal dev lane completed the descriptor emitter, then completed source admission for the 980-unit Process component pass. The component driver refused a transitive Cargo path before launching the pass. It wrote the Cargo unit graph before performing `requireCargoCompilerOutputPathsV1`, so the failing projection can be replayed against that graph without compiling again.

The largest plausible path shape repeats the long package and library target names in Cargo’s unstable build-directory layout:

```text
<build>/<platform>/<profile>/build/<package>/<16-hex>/out/lib<crate>-<16-hex>.<extension>
```

This shape is materialized by Cargo. The successfully rebuilt descriptor emitter logged a 224 UTF-16-unit library pathname beneath its real relocated `b/r/m/u/l/q7134ea` lane, including the package name in the parent directory and the target name in the filename. A WASI unit adds `wasm32-wasip2/`. The second shape in the guard, under `<build>/t/<32-hex>`, has no package-name repetition. The general controlled compiler path envelope also models both shapes and enforces the same 256-unit bound. Rustc’s compact `-Z temps-dir` route applies to temporary code generation files.

Normal warm component builds use the authenticated pooled lane at `<rust mount>/u/l/<seven-character id>`. The fresh-generation layout adds the longer `components/f<nonce>/b` prefix, and requesting a fresh pooled lane still uses the same pooled coordinate length. The existing compact compiler layout has physically owned build directories `<rust mount>/b/p` and `<rust mount>/b/r`, and corresponding target directories under `t`. Compared with the current seven-character pooled ID, this offers eight additional UTF-16 units. The shorter layout is available through the existing compiler store object. A caller selecting it must use whole compiler workspace writer custody before CPU admission, since it is the shared workspace. The writer API reuses already-held custody, so nesting a request for exclusive custody inside the current shared writer would fail to obtain the intended exclusion.

There is no general external alias port here. The native storage materialization check rejects symlinks in application paths and permits filesystem crossings only at declared shard mounts. A path budget fixture uses compact synthetic checkout-backed coordinates. It does not cover the current relocated machine root and the full Process unit graph together.

This audit was read-only. The main lane owns exact offending-unit reproduction and implementation.

## Repair and verification

The managed Process plan had 1,050 units. Exactly five modeled outputs exceeded the 256-unit boundary, all from the Stdio artifact tree view. The longest path on this host was 260 UTF-16 units. Cargo repeats the package name in the directory and the library name in the output basename. The crate now declares the shorter private library target `semio_stdio_artifact_tree_view`. Its Cargo package identity and lockfiles stay intact, and its two Rust reexports now use the emitted name. This keeps pooled compiler writer concurrency. The existing path guard keeps its upper bound and identifies any future rejected unit and path.

The model test reproduced the refusal, then passed with the declared Rust library name on modeled macOS, Linux and Windows layouts. All four path tests passed with 87,164 assertions, including the independent Ajv checks and path-width calculation. The native dev route restarted with Chrome hot reload disabled for stable acceptance. A separate locked Cargo unit graph resolved 750 host units. It showed the unchanged package ID and the new `semio_stdio_artifact_tree_view` target and extern name on the parent dependency edge. The selected manifest and reexports matched the live bytes. The formerly failing path shape shortened from 260 to 232 UTF-16 units.

## Locked managed dependency graph

The no-compile managed Cargo command below admitted all 663 source units and returned a 750-unit host graph. An independent Python check found exactly one root, `semio_s_artifact_stdio_contract`. Its edge to the unchanged package ID `semio-s-artifact-stdio-contract-editing-artifact-tree-view@0.1.0` names both the dependency target and the Rust extern crate `semio_stdio_artifact_tree_view`. The two contract reexports use that same identifier. The package ID therefore stays stable while the filename component loses 28 UTF-16 code units. For the offending WASI intermediate shape, that changes the measured 260 to 232. The separate canonical WASI route owns compilation and publication.

The actual managed cut was `sha256:86246b108dac3ff7ec47c3872521e184bdc3510913c1ea81776f827eeb8d16a7`. The target manifest, contract manifest and contract source were independently compared byte-for-byte against the live checkout in the sealed cut. The graph and source-admission log were written to `d1206-stdio-contract-managed-graph.log` in the ticket’s generated output.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --locked \
  --manifest-path '✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📦️packages/🦀️rust/Cargo.toml' \
  --lib -Z unstable-options --unit-graph
```

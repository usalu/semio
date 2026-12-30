# 🏭️ Browser module stages without the compiler area

## Run

`export PATH="$(dirname "$(ls -t ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)"):$PATH"`
`taskpolicy -c utility nice -n 5 bun "<ticket>/s26-stages.ts" --out ~/t/s26-stages/<empty dir>`

Defaults: component from `~/t/s26-wasm`, native transpile and Binaryen 130 as in the 26 December release, emitter `~/t/s26-wasm/release/semio-plugin-describe` (`--describe none` skips the cross-check). About 25 s. Work files stay in `~/t/s26-stages/run-*` (about 0.6 GB a run).

Replay against a release: `--transpiled <transpile stage dir> --reference <published module dir>`.

## Result

`~/t/s26-stages/sourcing` from component `3995d001…8b63` (314556482 bytes), descriptor `e29546cc…42db`. `sourcing-superseded` has an incomplete source list; do not use it.

## Proof (replay of 26 December, `replay-26`)

Input: transpile stage `cf2dc4f3…`, reference `.cache/b/p/m/browser/release/modules/🪵️sourcing`. 42 of 42 files identical: both metadata strip and `wasm-opt` cores, host shim, preview2 import rewrite, JSPI probe descriptor and JSON, bridge, receipt, transpile receipt, source list, `.semio-artifact.json`.

## Limits

- No raw component of an earlier release exists, so native transpile and the jco rewrites are not compared byte for byte. The binary has the digest of the 26 December stage key (`f934b0dc…`).
- The replay takes receipt identity and source rows from the reference; it proves their encoding, not their collection.
- Collected source rows cover all 19163 paths of the 26 December list plus 290 (path crates in the `cargo metadata` closure that the official build did not compile, and newer files). A superset can only report staleness too often.
- `provenanceSha256` is the real function over a synthetic observation (dep-info, no per-unit artifacts): it is not comparable with an official one.
- The native emitter cross-check has not passed yet: the prebuilt emitter speaks app channel 28, the S26 guest 25 (`plugin.channel-mismatch`).
- `.r/…/receipt.json` (browser receipt), vendor shims and shard worker are not written; they are outside the module folder.

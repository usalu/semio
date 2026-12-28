# 🧩️ TSX loader stage

Stage `~/.local/share/semio/tsx-loader-stage`, bases = live at 06:34–06:36 (unchanged at the last check). Not landed, no live edit. Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## One queued command (tests + staged promotion)

```
bash "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/tsx-loader-tests.sh"
```

Exit code = number of red steps. Nothing in it has been run.

## Live is not what the order described

g1-m18 wrote a third variant at 06:31:52–06:32:11 (tooling, contract, runtime schema, portable reader, snapshot, sites, bun loader, module-meta test). Live has held it since. In it:

- `🏗️native-bundle/📜️script.ts` (g1-m22) imports `closureSourceLoaderV1`, which live `sites` no longer exports, and passes `automaticJsx`, which the live runtime no longer reads.
- the module-meta test requires `jsx-loader.json`, which no journal holds.

## Decision that differs from the order: the JSX option

The stage keeps live's `jsxRuntime: "automatic-development"`, not g1-m22's `automaticJsx`. Probed with the same source:

| Bun | `automaticJsx` (`jsx: "react-jsx"`) emits | `autoImportJSX` alone emits |
|---|---|---|
| 1.4.2 (what `bun` is in the checkout) | `react/jsx-runtime` | `react/jsx-dev-runtime` |
| 1.3.14 (`~/.bun/bin/bun`) | `react/jsx-dev-runtime` | `react/jsx-dev-runtime` |

The live loader refuses an unadmitted `jsx-dev-runtime` edge only. The development runtime is the one that capture, loader and bundle name the same way under both versions. Tooling, contract, schema and portable reader therefore stay as they are live.

## The "9 built-in imports and the rewrite identified 1" block

Cause: g1-m22's loader (f4157bcf, 06:22:49) changed which specifiers `redirect` hands to the built-in rewrite: relative imports were counted with the built-in ones. When a source sends the rewrite to its token reader, a backtick inside a pattern hides every later import from it. Reproduced with f4157bcf's function and a constructed source: the exact message, `9` and `1`; live targets: passes. The importer of the morning's block is not recorded, so the link rests on that reproduction and the timing. The change is not in the stage; the module-meta test has a case for it.

## Files: final sha256, origin, what live loses and gains

| File | sha256 | Parts come from | Live loses / gains |
|---|---|---|---|
| `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts` | `6c77b9b00f846153f726900921888ed15ae039aedfe0ef0346388d1d41e2f4ae` | live b16d1c63 (g1-m18); `closureSourceLoaderV1` from g1-m22 87ca085c | loses an inline expression / gains the exported function |
| `…/🔏️authorizers/📦️snapshot/🟦️.ts` | `d3a6e89fb4359d1532d8794b8d28ecca42a062522dfce1d32424029e312e5902` | live 2b78da73; shared function as in g1-m22 aef28c01 | loses its own copy of the expression / gains the shared one |
| `🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts` | `8718e15fdd11387e437253c229ad74a99698781a87315fb6bbc16ee07409e33b` | live 1bef1e1a (g1-m18, with its refusal of an unadmitted runtime edge); shared function as in g1-m22 f4157bcf, embedded into the loader text | loses its own copy / gains the shared one. Not taken from f4157bcf: the redirect change, `automaticBunJsxOptionsV1` |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🏗️native-bundle/📜️script.ts` | `c2dfa32a30f966e013d6e592806d773ba5b3f4c783834b211ca3bbf544501878` | live 85eb999f (g1-m22), option renamed | loses nothing / works again |
| `…/🔏️closure/🧪️tests/🧠️module-meta/🟦️.ts` | `66f05ec437e3adee11bcd3ed7ad3a592acfbc978bf11e7d9ddf12322982665c2` | g1-m22 3570d8ed (overwritten on live) without its relative-JSX test, whose fixture was never published; development runtime; two new cases | loses g1-m18's 2456485a test that needs the missing fixture / gains the native-bundle test, the unadmitted-edge case, the 9-imports case |
| `…/🧠️module-meta/🔣️.json` | `7906a61b775425df9f334d9c9cb7f3afa26899fceb6530cb52773464b7c82704` | live b52ed6a1 (g1-m22) plus a stub JSX runtime, so no React installation takes part | gains two fixture files |
| `…/🔏️authorizers/🧭️sites/🧪️tests/🟦️.ts` | `5738ea2905c6b0b23243efb25bd27367ab85978a03a11ef75a14645774968ef7` | live 9301954b plus five cases | gains: loader table, TSX/JSX imports (TypeScript compiler as oracle), generic arrow, `.tsx` named by path, entry-site refusal and snapshot rows unchanged |

## Merges for the main session

`5a8-1-stage` and `b7-source-stage` write none of these paths. `sealed-faults-stage` writes `sites` and will be re-based on this stage.

## What "cannot be loaded" means here

This stage changes nothing about following: a `.tsx` named only by path is still followed, now read with the TSX loader. Keeping it a data input is `sealed-faults-stage`.

## Checks run

| Check | Result |
|---|---|
| change-sets tool check `--from tsx-loader-stage --live` | exit 0, 11 files (builder functions from live only) |
| transpile of the staged `.ts` | 0 bad |
| loader text of the staged bun module parses; staged snapshot module imports (scratch copy) | yes |
| fixture of the JSX case run natively with Bun 1.4.2 | expected output |
| `bash -n` of the script, parse of the proof | ok |

Not run: every test file, typecheck, the promotion. Not covered by a case: JSX through `compileNxAuthorizerSnapshotV1`; the strict Node parse (its file is not touched).

## The staged promotion

`tsx-loader-proof.ts` imports the promoter from the overlay of live plus stage and calls `promoteLiveTreeV1(overlay, sealed/🚪️entry, …, {isolatedStore, stage: true})`: sources are only read, the store is `~/.local/share/semio/tsx-loader-proof/store`, a staged result moves no pointer. It refuses when the overlay, its cache folder or the store resolves into the checkout. Two things it does write or touch outside: the capture memo under `~/Library/Caches/semio-repo/source-memo/` (keyed by the overlay path), and the boot check, which runs `repo leases status` and `repo capacity status` in the overlay; the overlay's dependency folders are links, so a dependency repair there would reach them.


## Result of the run at 07:05 to 07:17 (coordinator)

| Test file | Result |
|---|---|
| `sites` | 12 of 13; the red case had a wrong expectation (live gives the same answer). Corrected, run again directly in the overlay: 13 of 13, exit 0. New sha256 of the test: `13aba0cb4a54270550c5faa3fbd6f7e6d94a9c0c0743e155748ba5170f2886a6` |
| `sites/entry-sites` | 2 of 2 |
| `authorizers/entry-sites` | 4 of 5; the same case is red on live (the sidecar and at least one more file no longer name their parts by literal paths) |
| `site-rows` | 2 of 2 |
| `snapshot` | 5 of 5 |
| `module-meta` | 7 of 7 |
| `loader-bound` | 3 of 3 |
| staged promotion | NOT run: the overlay's cache folder is a link to the live tools, the script refused. `tsx-loader-proof.sh` gives the overlay an empty one |

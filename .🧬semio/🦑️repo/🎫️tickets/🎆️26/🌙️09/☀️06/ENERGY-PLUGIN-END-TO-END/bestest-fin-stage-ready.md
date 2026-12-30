# Fin patch stage prepared

`🗑️generated/fin` contains only normalized `fin.patch` and `patch-stage.json`: three existing production files and the existing importer root with both complete fin tests appended in `cfg(test)`. The 630/930 authored fixture paths are pinned by SHA-256. The preparation input `fin-stage-prepare.ts` checks that the original two tests and assertion counts survive, parses all four Rust postimages, invokes the actual Repo patch-stage reader, verifies returned bytes and checks the live preimages and pinned fixtures again. The cfg(test)-selected importer root is accepted by Repo’s compile-reference parser with both fixture references, in run `20261230T043136349Z-63021-n0ey5n`. No source copies, live edit or Cargo invocation.

The full importer cfg(test) source-closure attempt failed in `20261230T043112818Z-62036-kah7kl` with `Unsupported Rust compile expression at line 9: include_str`; the error did not name the source, so no complete cfg(test) admission is claimed. Tree-sitter parsing and the selected root parser are narrower checks, not typechecking. Stage freshness must be rechecked by the owner at execution.

When the guest permits native work, invoke from the repo root:

```sh
repo stage cargo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/fin --store=shared --configuration=prototype -- test --locked --manifest-path '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml' --lib fin
```

The explicit manifest selects the nested Energy model workspace. The patch-stage Cargo route resolves the relative manifest inside the managed overlay. Confirm that both regression tests are selected.

After the live gbXML fixture-reference correction, the exact prepared stage and current shared source passed the full importer cfg(test) source closure and actual boundary in `20261230T043408140Z-70666-iwtod4`: 23 source files, 225,835 bytes and 3,911 active lines versus limits of 32, 262,144 and 4,000. Embedded inputs were 13 files and 151,484 bytes versus 256 and 16,777,216. The stage reader and preimages were reverified after scanning. This is source admission, not Cargo compilation or a Rust test pass; 89 active lines of headroom remain.

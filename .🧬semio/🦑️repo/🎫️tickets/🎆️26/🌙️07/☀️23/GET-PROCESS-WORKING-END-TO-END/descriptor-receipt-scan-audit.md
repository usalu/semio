# Descriptor Release Receipt Scan Audit

The failed broad receipt schema test run `20261220T144007913Z-49186-6owr7r` reports OS describe Rust `release-tool`. The target router registers `DescriptorReleaseToolScript` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/📜️script.ts:27`; its direct import is at line 5.

`🏗️component-build/🟦️.ts:33–40` implements that handler: it awaits the descriptor build, derives the products artifact receipt path and calls `recordStoreContentV1` on it. Therefore the source indicates the handler explicitly records the published artifact; the failure alone does not demonstrate a missing recording call. This is a static source audit, not a runtime proof of successful publication.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧪️tests/🟦️.ts:220–238` scans the script and directly imported relative TypeScript modules for a fixed publisher-name regular expression. That expression does not include `recordStoreContentV1`, the recording API used here, so this valid handler is not recognized. Update the test to recognize the direct recording API with appropriately scoped evidence or cover this handler behaviorally; do not remove its recording call.


The repository-wide receipt test now recognizes an awaited or returned direct `recordStoreContentV1(...)` call in the handler source or an imported module, while an import alone does not count. Its timeout is 30 seconds because the full scan took 7.1 seconds locally. Focused red run `20261220T144416431Z-53885-vlceqx`; focused green run `20261220T144509527Z-54880-pigkuc` passed 1 test and 1,034 assertions.

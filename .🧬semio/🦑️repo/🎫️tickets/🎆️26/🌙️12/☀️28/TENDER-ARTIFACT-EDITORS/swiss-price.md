# Native single-rate Swiss quotations

The SIA codec verifies an E1S or CRBX quotation against the active CHF bill. It matches project identity, position order, codes, quantities, units and descriptions before applying the contractor's prices and effective VAT. The original model keeps its position IDs, codes and descriptive data. An explicit contractor price of zero is valid. An unpriced invitation or incomplete quotation cannot enter the comparison.

When the original invitation is available, Tender also compares the standard records and binds supplemental records to their originals. Changes to unsupported commercial or total fields stop the transfer. Prior IfA92 text streams can be matched against the retained invitation. The codec also prepares E1S and CRBX invitations and replies. The shared export function keeps the effective VAT rate so the caller can decide whether to issue a zero-VAT invitation or retain the rates in a split Swiss set.

## Verification

- The locked native SIA package passed 31 tests, including four single-rate bid tests. The tests use the shared browser fixture for signed amounts, negative totals, explicit zero, stale invitations, and incompatible wire changes. They also cover preserved supplemental records and original IDs when matching a converted native bill.
- The browser suite passed all ten single-rate quotation tests. The direct cross-runtime fixture uses fflate to package the browser CRBX input. Rust reopened that file. The browser then reopened native E1S and CRBX bids against their native invitations. The script verified the contractor markers and exact amounts in the standard streams. [Reproduction script](verify-swiss-price.mjs)
- The checks ran with the pinned Rust compiler and Node on macOS. The filled offer fixture and unpriced invitation exercise the supported record subset. Additional vendor terms still require separate validation.

## Reproduce from the workspace

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
manifest='✏️s/🔌️plugins/📑️tender/🗿️artifacts/sia/📦️packages/🦀️rust/Cargo.toml'
repo tools exec --light node -- "$ticket/verify-swiss-price.mjs" prepare
TENDER_SIA_BID_EXCHANGE="$PWD/$ticket/🗑️generated/swiss-price" \
  CARGO_TARGET_DIR="$PWD/$ticket/🗑️generated/swiss-price/target" \
  cargo +nightly-2026-07-20 test --locked --manifest-path "$manifest" --lib
repo tools exec --light node -- "$ticket/verify-swiss-price.mjs" verify
```

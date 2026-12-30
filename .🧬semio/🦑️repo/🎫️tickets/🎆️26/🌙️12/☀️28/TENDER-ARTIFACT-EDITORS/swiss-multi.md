# Native Swiss mixed-rate quotations

The Rust codec opens a Semio .sia.zip priced set or a .bid.zip of separate Swiss replies. Each effective VAT rate must appear once. Separate packages support genuine CRBX archives and supported E1S or 01S streams. The price transfer accepts explicit zero and negative prices and preserves tender metadata, item identifiers, order, quantities and VAT assignments. If the editor has the original unpriced .sia.zip, the codec checks the exact issued records against every reply. Without a retained request, the codec prepares and verifies a fresh canonical invitation from the bill.

The invitation export blanks position pricing while retaining the original VAT allocations. Bid exports mark every rate part with explicit contractor prices. The native codec reopens each CRBX component and the assembled set before returning the bytes. A damaged member, inconsistent rate or position, changed quantity, invalid path or incomplete price rejects the whole quotation. The codec bounds the ZIP and nested expanded data to 32 MiB and restricts the reply manifest to 64 KiB with up to 64 rates.

## Verification

- All 31 SIA Rust tests passed on macOS with the pinned nightly and locked dependencies. The mixed-rate tests use the shared browser fixture and cover swapped rates with identical bill structures, missing parts, mismatched source bills, explicit zero, changed quantities, duplicate rates and malformed archives.
- Browser codecs accepted the native request and native priced set. Rust accepted the browser request, priced set and separate reply ZIP with a mixture of CRBX, E1S and 01S. An independent Python ZIP and numeric record check validated member inventories, CRCs, wire VAT and explicit signed unit prices in four sets.

From the repo root, set `ticket` to this ticket directory and use the pinned Rust toolchain. This was the direct fallback after the repo runner waited for capacity.

```sh
node "$ticket/verify-swiss-mixed-bids.mjs" prepare
TENDER_SIA_MIXED_BID_TEST_DIR="$ticket/🗑️generated/swiss-mixed-check" \
CARGO_TARGET_DIR="$ticket/🗑️generated/swiss-multi" \
  cargo test --locked --manifest-path "✏️s/🔌️plugins/📑️tender/🗿️artifacts/sia/📦️packages/🦀️rust/Cargo.toml" --lib
node "$ticket/verify-swiss-mixed-bids.mjs" verify
python3 "$ticket/verify-swiss-mixed-bids.py"
```

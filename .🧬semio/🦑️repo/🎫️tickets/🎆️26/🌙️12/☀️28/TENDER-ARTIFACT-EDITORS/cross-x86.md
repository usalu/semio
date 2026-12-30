# GAEB X86 cross-runtime verification

The standalone harness builds GAEB DA XML 3.4 X86 orders with the browser's `prepareOrder` and reads them with the Rust codec. It uses the shared tender and order JSON cases. The single-rate and mixed-rate documents preserve the order parties, distinct dates and bill numbers, priced quantities, and supplemental mixed-rate position IDs. A native revision changes the first position's description and unit price from 2.67 to 9.91. The browser codec reads both native exports and the revised order.

The foreign order adds an acceptance term, a comment and a contract-date timezone. Rust and the browser read the same normalized order metadata. Rust returns the literal source bytes for an unchanged save and rejects an edit that would discard unrepresented data.

The Rust harness passed on the pinned nightly. Python's ElementTree and Decimal verified the three dates, party addresses, quantity and price fields, and the recomputed subtotal and VAT allocations. Libxml2 validated all seven harness documents against the publisher's DA86 XSD, edition 2026-09. [Publisher schema archive](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip)

## Reproduction

Run from the repository root. Place the DA86 XSD and its matching library from the publisher archive under the ticket's `🗑️generated` directory. The native fallback below uses the repository's existing Cargo package cache.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
scratch="$PWD/$ticket/🗑️generated/cross-order"
repo tools exec --light node -- "$ticket/verify-cross-x86.mjs" prepare
RUSTC=rustc RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= \
  CARGO_HOME="$PWD/.cache/b/r/m/cargo/home" CARGO_TARGET_DIR="$scratch/b" \
  cargo +nightly-2026-07-20 test --offline --manifest-path "$scratch/Cargo.toml" --test cross_x86
repo tools exec --light node -- "$ticket/verify-cross-x86.mjs" verify
repo tools exec --light uv -- run python3 "$ticket/verify-cross-x86.py"
xmllint --noout --schema "$scratch/../GAEB_DA_XML_86_3.4_2026-09.xsd" \
  "$scratch"/browser-{single,mixed,foreign}.x86 "$scratch"/native-{single,mixed,revised,foreign}.x86
```

# Native SIA exchange

The standalone Rust crate exposes raw E1S import and export and CRBX archive import and export. It uses the common Tendering model and emits deterministic IfA18 records. It reads legacy IfA92 CP850 or UTF-8 streams and current IfA18 UTF-8. Standard positions keep their NPK codes. Generic positions use unused reserve chapters. Line descriptions, quantities, units, prices and one document VAT rate are transferred.

CRBX uses the same ZIP library version 6.0.0 as the hub, confined to the archive implementation. Selected archive members must fit their size bounds and pass the ZIP integrity check. Duplicate members, invalid sizes and extra primary E1S members are refused. Native IDs and metadata survive between Semio applications through the same ZIP comment or JSON sidecar as the browser implementation. The native companion is replayed only when its projection matches the E1S bytes exactly. An independently changed E1S member takes precedence.

The plain E1S projection uses CHF and stores the common tender fields that fit the fixed-width record format. It cannot represent every CRB domain field. CRB certification and mounted native host testing remain separate from codec verification.

## Verification

Stable Rust ran eleven standalone tests covering the language-neutral SIA fixture, numeric and structural validation, legacy encodings, reserve placement, CRC failure, archive companion replay and stale metadata refusal. Native E1S output matched the browser output byte for byte for the basic and Lakeside Pavilion fixtures. The Rust reader opened the RUWA vendor CRBX and identified nine line items. The browser and Rust codecs read each other’s CRBX comment and JSON-sidecar packages. [RUWA vendor sample](https://www.ruwa-ag.ch/de/produkte/technische-unterlagen/musterleistungsverzeichnisse/ifa18-dateien)

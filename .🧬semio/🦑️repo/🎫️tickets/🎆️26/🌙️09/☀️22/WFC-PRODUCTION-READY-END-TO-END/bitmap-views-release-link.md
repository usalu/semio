# Bitmap views release linkage

The exact WFC release compile on retained cut 150b failed at Bitmap views: its production barrel referenced an inferences-root `mutations` module available only under `cfg(test)`, while brush also used the framework machine crate without declaring it. Prior to this repair the live views root, manifest, and brush were byte-identical to that cut. The Bitmap source-boundary and mounted-brush notes were reviewed before changing the source.

The views root now reexports the already-public `standards::v1::subsets::any::schema::mutations` owner in both expected namespaces. It supplies the existing aggregate `BitmapMutation`, `stroke_extent`, stroke point and limit, and the canonical paint, restore and restrict modules and builders. The views manifest directly declares the same `semio-framework-machine` package alias used by the editor. Brush, hand and mutation behavior were not changed. The host Bitmap lockfile was not touched; the sealed source producer owns generated release workspace lock membership.

The source/TOML contract probe failed on the old barrel (`20261228T132447559Z-61775-f8uea3`) and passed after the repair (`20261228T132603099Z-67473-aybn35`). It inspects the actual public declarations and uses Python's TOML parser to resolve the direct machine package. The established WASI source closure completed with 11 files (`20261228T132603101Z-67472-rby9b0`). These checks do not type-check Rust or exercise the brush; no heavy build was started. A fresh source cut and normal compiler verification are required.

Current SHA-256: views root `9c096ee14569d5c4f89d3e1f7428f846b5df9c19856700525a092ae213af93f6`; views manifest `01dc4428422badb8f9d7ab69df24fe95cde157231bd8a7e158a69e5ba8282469`.

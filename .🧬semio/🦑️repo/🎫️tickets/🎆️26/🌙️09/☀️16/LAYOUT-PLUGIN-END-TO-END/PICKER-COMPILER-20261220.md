# Picker Import Compiler Repair

The Layout import worker now uses the public raster dimensions API, validates the WebP RIFF extent against the retained picker source, obtains the extent through the validated current input, and keeps the receiver close error type explicit through inference. The existing image fixture now records the expected media types and dimensions, and a neutral case exercises a mismatched WebP extent.

Pinned Sharp agrees with all four accepted image fixtures. Pinned nightly rustfmt parsed the worker and mounted upload module but returned 1 for formatting differences in the existing compact sources. No Cargo build was started, and Rust typechecking and the new unit case remain unverified.

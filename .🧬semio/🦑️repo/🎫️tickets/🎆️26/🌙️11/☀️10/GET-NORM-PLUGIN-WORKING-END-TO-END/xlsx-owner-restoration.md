# XLSX owner restoration

Restored `packet-writer.rs` from the retained inline clipboard packet format, writing JSON incrementally within the clipboard byte limit. The writer preserves empty, boolean, finite numeric, shared and inline string, error, formula, array, origin and sheet representations; invalid numbers and missing shared strings are rejected.

Restored `picture-raster.rs` using retained PNG byte, dimension and pixel limits, and bounded baseline JPEG marker and dimension checks for the current JPEG viewer path. Added the referenced JPEG and two-cell viewer fixtures using the existing neutral picture workbook. The system image tool verified the JPEG dimensions as 40 × 20; the actual image passed the raster owner and both workbooks passed ZIP/XML and embedded-image checks.

A small standalone Rust harness compiled both owners with a lightweight stand-in for the JSON number type. SQLite JSON functions independently validated escaped Unicode/control text, formula and array output. The harness also checked missing shared strings, non-finite numbers, byte limits, a neutral baseline JPEG frame, unsupported media and truncation. All checks passed. This does not substitute for the full crate integration test, which was not run under the shared memory constraints.

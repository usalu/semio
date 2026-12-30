# ASIF: readable receipt (format not switched)

Patch: `asif-readable-receipt.patch`. **Apply after `inspection-old-format-torn.patch`** (they share the inspection test).

- Two closed receipt shapes: raw with `size`, `format:"asif"` without `size` (`🧬️schema` and `🧱️fixed/🧬️schema`).
- Readers compare the backing through `🪪️backing` (storage root, cleanup command, fixed, image retirement, commitment, boot); Rust `grown_receipt` writes no `size` for ASIF.
- No image is born as ASIF; nothing about creation changes. Not covered: directory images (their own envelope, raw only).
- Checked earlier: identity test 4/0 with the schema part. **Open:** retirement test was 1/2 because it lacked the new port (added in the patch, not run); image retirement and commitment edits were added afterwards and are not run; Rust not built.

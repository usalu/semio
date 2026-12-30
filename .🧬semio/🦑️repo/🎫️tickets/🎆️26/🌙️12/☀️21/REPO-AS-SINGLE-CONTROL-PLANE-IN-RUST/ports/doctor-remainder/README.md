# doctor-remainder (report patch, doctor half; Rust, NOT COMPILED)

Independent. Deletes nothing. To be compiled and tested with the next round after "install done".
`sh apply.sh` checks, `sh apply.sh --apply` applies.

`repo doctor` took `image.json` alone for a published image, so a receipt without an image passed as healthy. The graph
probe now needs the receipt and a backing (`fixed.dmg` or `fixed.dir`); a remainder appears in `graph.image-missing`.
The probe test gains the receipt-only case. Not checked: rustfmt, compile, tests.

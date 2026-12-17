# Segmented Clipboard Text

The staged XLSX packet decoder now uses a small-string owner when the original JSON span is at most 4,096 wire bytes. Larger strings, errors and formulas, including array formulas, use the existing semantic `PagedText` owner. The wire ceiling stays at 1 MiB. The limit on the small-string storage choice does not reduce allowed input.

The generic writer accepts one bounded UTF-8 block, then deposits it under separately quoted page and copy grants. A scalar may cross physical pages. Consumers can borrow a funded one-page window only after the complete value is transferred. A queued block and the page backing remain in the same writer through cancellation. Its retirement cursor retains the queued inline state before stepping through the existing paged text retirement. The typed paste consumer and formula reader borrow these owners without flattening. See [the writer review](paged-text-writer-review.md) and [the packet consumer record](native-packet-consumer.md).

Independent checks passed for four long-value and scalar-split cases, 12 packet ordering cases, six cancellation cuts, 12 openpyxl placement and relocation cases, and 94 neutral page partitions. Two native laws are staged to exercise actual escaped UTF-8 across a page boundary and mixed small/paged native packet ownership. The Rust code has not compiled or run. The two combined patches passed a read-only apply check against 26 exact workspace path records.

The current staged crate placement adds a first-party paged-text dependency to Pack JSON. The repository has 184 Cargo lockfiles that reference Pack JSON. The native build has not verified the affected locks. Keeping generic JSON block production separate from the XLSX semantic text author would let the editor own that dependency and avoid propagating it through unrelated Pack consumers.

There are two earlier contiguous owners in live clipboard ingress, the reserved request's wire record and the copied packet bytes. They can still exceed the guaranteed release share. Existing worksheet and XML mutation authors also still expect contiguous scalar strings. The staged segmented owner therefore does not yet establish end-to-end bounded cancellation or a mounted large paste.

Verified checkpoint `🗑️generated/native-json/native-xlsx-segmented-text-cut.tar.gz` contains 21 members with SHA-256 `91155f1dbef9d01d6c859159e3c7800874f3914bbbc8a1a9fcad9ec028e2e28c`.

Superseding stage places the paged ownership dependency in the XLSX editor and leaves Pack JSON's dependency graph intact. See [the separated text and request extent record](clipboard-action-extent.md).

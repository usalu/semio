# Pixels Codecs Build Repair

NodeGraph Cargo session 1924 failed at nine errors in semio-framework-pixels-codecs: missing filtered_index and reservation_failure helpers, five private CRC uses, and the removed from_plain_pages RGBA cursor constructor. The diagnostics were retained in the Cargo fingerprint output.

The shared PNG work module now supplies filtered scanline indexing and exposes its CRC to sibling paged work. Reservation failures retain the original work error or propagate the allocation refusal with copied and allocated byte receipts. PagedRaster delegates retirement to the existing generic PagedList RetireOwned implementation for RGBA arrays; it does not flatten pages or reclassify samples as octets. Existing paged URI fixture tests cover independent vectors and cancellation; the original PNG suite has independent decoder and funding tests. No compiler was launched on this lane because the NodeGraph owner is retrying the build.

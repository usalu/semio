# Retained image Original integrity

The Layout image-export reader previously accepted the content address from the Original Open receipt and checked the owner and extent of each page. It now also checks the collected bytes against the exact address supplied by the Store-qualified link. That address uses BLAKE3. Package export's separate SHA-256 digest describes ZIP contents and remains under its existing owner.

The check sits in Layout's `OriginalImage` turn after the host reader reconciles and yields the complete page owner. It streams at most 4,096 bytes from one contiguous page segment per turn, quotes the page depth and retained copy budget, and gates progress on fuel, deadline and cancellation. The hash state uses the existing repository-owned implementation. No decoder or embedded-image writer receives bytes until the result matches the declared address. A card with a preview keeps its existing fallback and availability warning after a refused body. Ordinary proxy-first selection and the shared media APIs were preserved.

## Proof

| Case | Expected retained result | Observed |
| --- | --- | --- |
| Exact 10,037-byte fixture | Accept the declared address | Accepted |
| Same-size fixture with a modified byte | Refuse before embedding | Refused |
| Fixture truncated by 19 bytes | Refuse against the full Original's address | Refused |

The standalone Rust witness compiles the live digest module against the actual repository hash implementation and runs each case across 1,024-byte and 4,096-byte segmentations. Run `20261227T084600251Z-75867-90ijgo`. The independent `@noble/hashes` witness checks all fixture digests and verifies the mounted SVG card fixture's pinned Original body and distinct wrong-body PNG. Run `20261227T084600296Z-75869-6ojxgy`. The mounted regression now offers a valid different PNG under the expected receipt address and expects the existing fallback warning. The five touched Rust files passed pinned syntax and path checks in `20261227T084600258Z-75868-eod25u`. The mounted native suite was not rebuilt. No frozen cut changed.

```sh
repo tools exec --light python -- "$TICKET/original-image-digest-rust-probe.py" "$LAYOUT_EDITOR"
repo tools exec --light node -- "$TICKET/original-image-digest-oracle.mjs" "$LAYOUT_EDITOR/📤️export-tool-job/🔗️asset-source/🪪️image-digest/🧪️tests/🔣️.json" "$LAYOUT_EDITOR/🧪️tests/🔬️unit/card-original.json"
```

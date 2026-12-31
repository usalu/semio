# Composing and retaining a BRep preview

The browser composes one GLB from a checked preview and its original SBRP source. The existing model validator checks preview metadata and its current attachments. The composer checks the source envelope, extent and identity prefix, appends the exact original bytes as a bounded raw buffer view and leaves the existing geometry bytes intact. The browser writer uses immutable Blob parts, and the same GLB framing routine writes normal assembled mesh exports. A computed extent check detects runtimes that drop Blob parts.

A 10 MiB preview fixture reads less than 2 KiB of preview metadata before composition and reads only the 1,037-byte original header and identity prefix. The independent Khronos validator accepted the output. The tests verify exact original and preview bytes, duplicate source rejection, malformed source refusal, and the final output limit. The supported generated preview contract is one embedded binary chunk with an ordinary primary buffer.

The real Block-to-Puzzle component exchange recomposed an 819,824-byte retained GLB from its existing geometry and the exact 19,169-byte BRep original. Its streamed catalog was 820,193 bytes. The browser writer and ordinary Puzzle picker recovered the exact geometry and original. Python independently verified the ZIP CRC and exact members. This harness uses a browser-style File because Bun's host file object omitted the lazy parts from a composite Blob.

Verified file staging now compares the guest-reported flat BLAKE3 and extent while writing the same selected bytes into the already existing content-addressed byte tree. Flat digest and tree reference are separately checked. A mismatch after an earlier write window retires the actual temporary holder. A transient retirement refusal preserves that holder for the picker close to retry. The ordinary staging path retains its existing digest and custody behavior.

- Composed preview and assembly tests with scoped TypeScript passed in 20261230T192657568Z-81001-xpixv9.
- The exact composition-to-catalog component exchange passed in 20261230T192908964Z-87252-4r7opz.
- The 184 model and signed catalog shell tests passed in 20261230T193103339Z-92223-qeoslp.
- The ten byte-file custody tests and scoped TypeScript passed in 20261230T193446471Z-3917-h8kmmt. The test for a temporary holder left behind reproduced before the fix in 20261230T193414073Z-2118-ti4158.

Production standalone raw BRep import still needs the natural file action to connect its authenticated source, preview and retained publication. The paid native reader-to-ingest owner is present. The host still needs a source-scoped, budgeted tree writer and signed acknowledgement of its stored root. The current native wallet harness did not obtain capacity. [Native ingest and host requirements](📓️natural-brep-archive-ingest.md).

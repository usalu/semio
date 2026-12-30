# CRBX attachment management

The CRBX attachment helpers list regular attachment names and declared sizes, read exact attachment bytes with checksum verification, and repack additions and removals. Attachment paths are portable relative paths. Traversal, reserved device names, file/directory conflicts, ambiguous Unicode or case aliases, and duplicate operations are refused. Names can include ordinary internal spaces and Unicode text. Listing omits directories and the primary E1S and native companion. The helpers protect both native companion representations and keep the raw archive comment.

An ordinary attachment can be replaced by explicitly removing and adding the same exact path in one transaction. An X5-linked file cannot be removed or replaced because its reference belongs to the protected E1S. New attachments are independent archive members. An unrecognized X record prevents a removal because its references cannot be safely resolved. CRC checks and ZIP size limits apply before the new archive is published.

The repacker retains each untouched member's local record, compressed data, timestamps, permissions, extra fields and directory comment. Its central record changes only when the local offset moves. This includes the E1S, native companion and directory members. Additions and replacement payloads are stored with updated CRCs.

All three focused CRBX attachment tests and 42 related SIA, XLSX, layout and bid report tests passed. An independently written fflate package verified exact returned attachment data, safe replacements and binary comment retention. The raw local records and central metadata of every remaining member were compared to the original archive. Strict TypeScript checking passed.

# Linked snapshot browser linkage

The production React distribution linker followed 2,502 modules in `20261229T151338023Z-93018-ba21hy`. Its only error was an import of `naturalSnapshotPinV1` from Open and Bind. The separate linked-read test reproduced the missing export before any case could run in `20261229T151508564Z-95633-bgwuvw`.

Open and Bind no longer owns snapshot capture. Linked Artifact Source now verifies its selected Pack bytes with the existing first-party BLAKE3 hasher, with the original 64 KiB boundaries and cancellation check between browser turns. It retains the existing exact length check, separate open or kept lookup, and byte clearing for a rejected candidate.

The language-neutral linked-read fixture, Ajv schema oracle and Noble BLAKE3 oracle passed all 18 cases and 50 assertions in `20261229T151534251Z-96299-xpx6lo`. These cover accepted and corrupted pinned blobs, keeping an actor private, stale revision refusal and cancellation. The complete distribution linker rerun linked 2,502 modules with zero unresolved exports or modules in `20261229T151546267Z-96634-nxq8bs`. The exact frozen file also matched the live repair in `20261229T152251560Z-47013-xir4by`.

# Live import audit 17:21

Literal audit `20261228T172134641Z-29744-otkkr4` scanned 5,248 OS, replication and Process sources. Its only missing files are the active Store cohort: `turn-effects/publication-receipts.ts` and `tracked-legacy-send/🟦️.ts`.

Named audit `20261228T172134641Z-29745-kgfes7` scanned 2,341 production sources and found one additional type blocker: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts:2` imports `NativePinnedLocalSiteSourceV1` from `🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts`, which instead exports `PinnedLocalSiteSourceV1`. This is a type-only import.

Named audit excludes tests and package aliases; literal audit examines explicit relative typed or JSON extensions and includes tests. Neither is a build or a full module-resolution proof.

The stale distribution type recurred after the earlier 15:28 correction, as reported by the coordinator. Restored all three references to the owner’s existing `PinnedLocalSiteSourceV1`; no alias was added. Focused named audit `20261228T172306098Z-34145-4roaec` scanned 38 distribution files with zero missing named exports.

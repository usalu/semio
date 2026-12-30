# storage-faults

Independent of the other patches (same root `🟦️.ts` as registry-routing, other places). **Changes accounting that
guards deletion: second reader.** `sh apply.sh` checks, `sh apply.sh --apply` applies.

1. `settleAbsentNativeStorageChildV1` released the charge without looking again. It now requires the directory to be
   absent at every authorization, also just before the journal write; a directory that cannot be read keeps the charge.
2. Schema `FundingPublishedBacking` forbade `format`, so every ASIF backing was refused. It admits `"asif"`.
3. The journal transaction publishes its phases again (`⏱️progress` was no longer called) and `append` again takes
   the observer of a possible mutation.

Who chooses ASIF: the backing policy (`🍎️image/🪪️backing`), for every new fixed image on Darwin major 25 and later
(macOS 26+). Blocked until this patch: every funding replacement over such a backing (growing a published artifact's
funding), on those hosts. No Rust implementation of this shape exists; the schema is the only declaration.

Checks (tree copy): settlement 3/3 (new "unreadable" row); append-boundary 1/1; funding replacement 10/10;
progress 1/1; retirement-backend 16/16; funded-retirement 11/11.

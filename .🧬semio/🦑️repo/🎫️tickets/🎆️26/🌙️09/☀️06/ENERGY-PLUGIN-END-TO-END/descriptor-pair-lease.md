# Descriptor pair lease import

## Recovery and release retry

Release `20261227T085107594Z-91888-5x3qne` exited 75 after 61,015 graph source observations. The driver imported a missing descriptor pair lease module from both the planning snapshot `sha256:08c0eff7b727` and the live checkout (`g1-m15-616`). A recursive import scan (`20261227T085833169Z-11663-pa7ubr`) followed 4,133 local TypeScript files and found this one unresolved relative import. That scan did not cover aliases or computed imports.

Authenticated reads on `g1-server`, `g1-m22` and `g1-m21` agreed on 679 bytes with SHA-256 `a4146e233597cf832d14721ff91687ed5c97ce1fbe6d61ade214b29f373c9720`. The existing repository lease dependency was present locally. Managed probe `20261227T085839821Z-12050-vk6d4a` checked the exact path, size and digest before restoring those bytes with an exclusive atomic link. An existing concurrent file would have been verified and preserved. The restored lease and the actual component driver both imported successfully in `20261227T085903127Z-13190-a1hfbl`.

Full three-component retry `20261227T085917767Z-13904-hoh3iv` captured planning snapshot `sha256:13a8a6cab7cb` with 209,573 files in lane `main`. Check `20261227T090112096Z-18614-xe522a` verified the exact restored descriptor lease and the recovered XLSX module in `/Users/ueli/.l/3f08/s/main`. Graph and native release results are separate from this input verification.

The retry completed all 68 graph owners after 165,394 source observations and reached sealed graph publication. `g1-m15-616` is resolved. The browser compiler and XLSX source admission checks are downstream.

## Initial investigation

The active graph run refuses the missing relative import withDescriptorPairWriteV1 from 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🔒️pair-lease/🟦️.ts. The live directory and exact path in extant 3f08 c/s generations were absent when inspected. A repository source search found only its driver import and call, not another definition or a proven moved equivalent. The caller at 🏗️build/🧩️driver-stages/🟦️.ts:312–317 wraps describe write mode for a concrete owner root, using the existing lease directory, signal and issued reader control before the compiler workspace stage writer. Replacing it with an unrelated writer or removing it would change custody semantics.

The writer compares JSON and Pack then stages and separately renames each file in 🖨️describe/🧩️component-stage/🟦️.ts:76–85,129–138. A per-owner writer lease prevents competing writers from interleaving, but two renames alone do not guarantee simultaneous visibility to uncoordinated readers; no reader participation has been shown. This investigation establishes neither a safe substitute nor an atomic two-file read protocol.

Read-only TypeScript preprocessor traversal of static relative imports reachable from the driver examined 4,133 local files and found only this one missing relative target (run 20261227T085833169Z-11663-pa7ubr). That check does not cover aliases, computed imports or runtime validity. Peer custody investigation is separate; no source or lease policy was modified here.

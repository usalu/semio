# Reachable Git History Audit

For remote losing versions still absent from the current file, local lost directory and fleet blob store, this read-only audit enumerated objects reachable from local refs for each exact path, filtered blob sizes, and checked SHA-256. It does not cover unreachable objects, other machines, renamed paths or unrecorded edits.

| Origin | Path | Matching blob | Path objects | Size candidates | Note |
| --- | --- | --- | ---: | ---: | --- |
| g1-m14 | .git/objects/11/f1501c8838e9019a371cf6035b3ab26c150669 | none | 0 | 0 | Git object ID is present; compressed byte identity unproved |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json | none | 42 | 0 |  |
| server | ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock | none | 43 | 0 |  |
| server | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts | none | 4 | 0 |  |
| server | ✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock | none | 46 | 0 |  |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json | none | 41 | 0 |  |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts | none | 40 | 0 |  |
| server | ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock | none | 43 | 0 |  |
| server | ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock | none | 57 | 0 |  |

No conflict was acknowledged and no retained content was overwritten.

At 00:54 UTC read-only `repo tools exec --light git -- count-objects -v` reported 5,672,819 packed objects in four packs and 12,834 loose objects. A repository-wide unreachable-object search has not been run while the install is under memory pressure; it could require examining millions of object metadata entries. Git also reported one temporary object file; no cleanup or modification was attempted. The three post-pause local versions remain in the verified ignored archive, and the nine unmatched older remote versions remain unresolved.

At 01:02 UTC the nine still-unmatched entries were checked against the fresh ledger. Their conflict times are December 11–13 UTC, before this ticket opened on December 20: eight losing versions belong to `server`, and one is a compressed Git-object path from g1-m14. A later m07 conflict on one same path is a separate row and was retained. The dates do not prove these older bytes are safe or establish when the machine originally joined; they scope the unresolved evidence.

At 02:53 UTC a bounded Git object search was prepared as `search-unreachable-blobs.py`. It enumerates blob metadata once, hashes only objects with the eight missing source versions sizes, reports progress, and writes its result under the ticket generated directory. Syntax and the repo-wrapped Git batch stream were checked. It was submitted through the repo MCP capacity gate with a 1024 MB request; its tool cell is `g5:4008`. The MCP launcher itself was observed waiting for a 512 MB command grant behind existing work. No result or recovery is claimed yet; the compressed Git-object conflict is outside this search.

At 02:58 UTC MCP cell `g5:4008` ended with its 300-second tool-call timeout. Its launcher PID 98160 no longer existed and capacity no longer listed its request; no search result was written. Because the MCP call could not survive the capacity wait, the same operation was resubmitted through the `repo capacity run` CLI as session 79557, run `20261221T025844433Z-20390-dusntz`, which reported it was queued behind the readiness install and other work. No Git enumeration has been observed yet.

At 03:28 UTC the capacity-gated all-object scan completed successfully: 1,298,821 blobs examined, 42 size candidates, and all eight missing historical source versions matched their recorded SHA-256 and size. The full Git object IDs and paths are in `🗑️generated/unreachable-blob-search.json`. They were independently read again and preserved under their SHA-256 names in the ignored archive `🗑️generated/recovered-remote-blobs.tar.gz`, SHA-256 `55be3bd18f8fe15b532e292c11725de786fa653c7ba0e2644630885b243b3c5e`; every archive member was read back and verified (run 20261221T032944163Z-46757-gqq00d). No source file was restored over the live tree.

The remaining unmatched conflict is a 405-byte compressed loose Git object from g1-m14. Its loose file is absent here, but Git resolves the corresponding object ID as a blob. Its 462-byte logical content was separately archived and read back in `🗑️generated/git-object-content.tar.gz`, archive SHA-256 `8d07734a080448babd63d1338f0a8b2cfd9f86ce50d841fd52c291c826f36f43`, content SHA-256 `a41aef60a0055c762675ae57b847fe88d35f95830c672ff45d8a1dd506d08363` (run 20261221T033019246Z-47702-t7agbq). This does not verify the exact historical compressed bytes or prove that the conflicting loose file held a valid object. Both archives remain preservation inputs and must not be deleted until independently secured.

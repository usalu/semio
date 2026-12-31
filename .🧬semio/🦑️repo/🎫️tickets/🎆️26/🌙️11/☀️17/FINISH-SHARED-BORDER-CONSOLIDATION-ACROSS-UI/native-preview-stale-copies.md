# Native-preview restored-copy audit

Read-only comparison of `os-types-native-preview-ownership.log` against staged deletions in the OS store and renderer found 42 live diagnostic paths marked deleted in the index. Git `hash-object --stdin-paths` and `ls-tree -r HEAD` matched 39 of them to their HEAD blobs at audit time. Most are tests; identical HEAD bytes and a staged deletion alone do not prove a file is safe to remove. The following source groups additionally had no production symbol callers in the searched OS modules, and each appeared directly in the preview errors:

| Relative to renderer `🧑‍🎨engine/🧱️elements` | HEAD blob | Preview symptom and references |
| --- | --- | --- |
| `🏛️ShellHost/📤️document-transfer-tabs/📥️import-progress/🟦️.tsx` | `973569824797e07fa86c3ad9db71b487a20cda2a` | Missing `TaskManagerDocumentTransferV1.intent`; its only found caller is its staged-deleted, exact-HEAD `🟦️.test.tsx` (`621c01e7124c9098ea122dfa4521436a203e0107`). |
| `🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/folder-source.ts` | `4960ab7ce4ccfebbbdfe4e52b5a7e00437170cda` | `BufferSource` mismatch; found caller is staged-deleted `folder-source.test.ts`, which must be checked together. |
| `📚️DocumentLibrary/💾️save-notice/🟦️.ts` | `a34448e74773e5eea2ca6fbee172b17fba73a832` | Deleted schema labels; found caller is staged-deleted, exact-HEAD `copy-notice.test.tsx` (`e48d9054bc948693f1c01b99c38d8a9c43faa3fa`). |
| `📚️DocumentLibrary/🖼️thumbnail/🌐️browser/saved-world.ts` | `174d7d1ea62d4970e0d6d501bd0e4e3fd329bc91` | `WorldPolicy` missing from current schema; no external symbol caller found. |
| Same folder, `world-picture-difference.ts` | `e5f87042759e7fe411e75e8759d5c4327d7d0192` | Same schema error; imported by the candidate owner below. |
| Same folder, `world-picture-host.tsx` | `5c45b097602aad88484fa960e0f705ef28f4a26a` | Same schema error; imports candidate owner as a type, no external symbol caller found. |
| Same folder, `world-picture-owner.ts` | `24940a66aaff960bdb695974ba48e53b8f1fe99c` | Same schema error; its only found importer is candidate host. |

The deleted-index and exact-HEAD `📐️Canvas2dHost/🧭️navigation/📐️content-bounds/🟦️.ts` is explicitly **not** a cleanup candidate: live `🧭️navigation/🟦️.ts` and `🗂️layers-session/🟦️.ts` import it. The active folder-capture custody test also matched HEAD but exercises existing `createFolderArchiveCustodyV1`; it is not proposed for removal merely because its route module was removed.

The cleanup rechecked source and test references, then verified the staged deletions and exact archived bytes for each group immediately before removing the ten copies. Canvas2d content bounds and the active folder custody tests remain present. A subsequent native-preview snapshot found 1,047 diagnostics across the OS and its dependencies while other work was ongoing.

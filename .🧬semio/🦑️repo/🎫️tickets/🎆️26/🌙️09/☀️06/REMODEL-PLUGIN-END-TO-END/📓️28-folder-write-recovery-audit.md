# Folder write recovery audit

The live folder capture and session teardown import three symbols from folder write: `afterFolderCaptureRetirementV1`, `createFolderArchiveCustodyV1`, and `FolderArchiveCaptureBusyV1`. During the audit the other exports `acknowledgeStoredFolderMutationsV1` and `resumeBlockedFolderArchive` were present again.

The ticket’s `🧪️folder-capture-intermediate.patch` retains an older implementation of `createFolderArchiveCustodyV1`, but neither other symbol. Its queue and result shapes predate the current `followed` and `retryAfterMs` contracts; it is not a complete recovery patch. Searches of the live store and inspected private source cuts did not locate the full implementation; this is not an exhaustive claim about every ticket or peer.

Live `📁️folder/🔐️capture/🧪️tests/🟦️.test.ts` and ticket `🧪️folder-capture-exclusive.test.ts` cover exclusive custody per state, client and generation binding, in-flight coverage, no duplicate or foreign submission or cancellation, preservation of charges and unsaved status through retries and late coverage, and retirement before teardown or discard. Followers and conflicts must not acknowledge unsaved edits.

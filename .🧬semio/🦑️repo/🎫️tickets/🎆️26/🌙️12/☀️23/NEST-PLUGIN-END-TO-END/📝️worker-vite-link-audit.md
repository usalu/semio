# Worker Vite link audit

The live folder writer imports `equalByteArrays` from hub-outbox, where it is private; the real exported function is `🏪️store/🧮️bytes/🟦️.ts`. The held `56bdf373d8dc` writer imports that function directly using `../../../🧮️bytes/🟦️.ts`.

The folder capture consumer imports `FolderArchiveCaptureBusyV1`, `afterFolderCaptureRetirementV1`, and `createFolderArchiveCustodyV1` from the writer; session teardown also imports the retirement callback. No definitions for these three were found in the live framework tree or held 56bd store tree. The held tree has the same unresolved consumers, so its successful linkage is not established by this inspection. This is a missing custody implementation, not a proven barrel-only fix. No build was run here.

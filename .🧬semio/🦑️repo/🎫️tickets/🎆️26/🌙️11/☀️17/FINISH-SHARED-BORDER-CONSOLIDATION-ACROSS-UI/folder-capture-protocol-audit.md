# Folder capture protocol audit

The TypeScript errors came from two restored copies. The store's `🏪️store/👷️worker/📁️folder/🔐️capture/🟦️.ts` and the shell's `🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/📡️capture.ts` had no callers or worker dispatch routes. The cleanup compared their live bytes with the archived Git blobs and confirmed staged deletions immediately before removing both copies. The active writer and archive custody remained in place.

The active folder autosave path currently starts at `🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts:73` and uses `readOwnedDocumentArchiveV1` in the sibling archive-owner module. That reader verifies plugin ID, numeric instance, document identity and session lifetime. This path does not call the new capture client.

The public message union, wire parser and worker ingress have no declarations for the six retired folder-capture messages.

The existing custody runtime tests pass (three tests, 15 assertions):

```sh
repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🔐️capture/🧪️tests/🟦️.test.ts'
```

After cleanup, seven Bun tests passed across the live writer and store custody, and the canonical React configuration passed eight tests for the active shell archive owner.

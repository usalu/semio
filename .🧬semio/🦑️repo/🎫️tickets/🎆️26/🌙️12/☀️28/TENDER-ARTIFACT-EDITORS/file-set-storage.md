# Local project file set storage

The tender journal upgrades its IndexedDB schema to version 3. It keeps existing projects, bill events, source files and checkpoints and adds two stores for project file sets. One stores compact save and forget events indexed by project. The other stores payloads as array buffers with exact file names, MIME types, modification times and optional stable item IDs. Restoring a set reconstructs its files. Browsing sets reads metadata alone in reverse save order. The metadata includes the distinct stable item IDs of linked graphics, allowing a position lookup without reading its file names or bytes.

Explicit saves check the selected project and its latest bill revision in the same transaction that writes the metadata and file payload. They do not create a bill revision. Multiple sets can refer to the same revision. Imports write the bill event, optional source and file set together. A conflicting import can retain the same files with its conflict document, using the conflict ID in the set metadata. Forgetting a set appends a project-scoped tombstone and releases its file payload in one transaction. Explicit UI actions control which saved set to restore.

The Playwright test ran against Chromium’s IndexedDB. It verified a populated version 2 migration, metadata-only listing, newest-first ordering, byte and file-property round trips, validation, project isolation, explicit saves without a new revision, inter-tab revision conflicts, project switching during a save, rollback of conflicting imports, independent conflict recovery and tombstone deletion. Issue storage and attachment-link validation tests passed in the same run.

```sh
tender='✏️s/🔌️plugins/📑️tender'
node --test "$tender/🧪️tests/file-sets.test.ts" "$tender/🧪️tests/project-files.test.ts" "$tender/🧪️tests/issues.test.ts"
```

# Folder save of documents with members

Stage: `stage/` in this ticket. **The Rust code is uncompiled and no Rust test has run**: this session was not allowed to run Cargo. Nothing has landed.

## Findings

All three held up. They were confirmed by reading the code, not by reproducing them.

| Finding | Result | Cause |
| --- | --- | --- |
| A save keeps only the parent | Confirmed | `persist_folder_guest` read the pair with `ReadDocument`; the MCP host never sent `ReadDocumentArchive`. |
| A member-only edit writes nothing and reports success | Confirmed | It returned `Ok` as soon as the parent pair was unchanged. |
| An existing archive goes stale | Confirmed | `append_checked_with_sync` put the new parent into the old archive and kept the old members; a load keeps archived members. |

Two more faults in the same path, also fixed:

- After a failed load or a cancelled command the guest was gone, but the save still ran. It could read a fresh empty guest and overwrite the stored document.
- After a refused save the guest kept the edit that had been reported as refused, so a later save could store it.

## Why the save does not store every live member

A GIS map's `drawing` and `value` are derived from the map and keep fixed ids. The guest does not refresh them after `addFeature`. If the save stored them, a reopen would keep the old copies and the new feature would be missing from them. That would break the path that works today.

So the save stores only members the guest cannot derive again: edited, imported and added ones, and the owners of those members.

## How it works now

**Load** (`load_folder_document`): the guest gets the parent and only the edited members. The host compares what the guest derives with the stored unedited members. Any that differ are supplied in a second load; a third load supplies everything. The host remembers which members the guest derived itself (`FolderMemberRoster`).

**Save** (`persist_folder_guest`):

1. Read the parent and all members in one `ReadDocumentArchive`.
2. Drop members that are still exactly as derived.
3. Compare parent and members with what is stored. If nothing changed, write nothing.
4. Append one event, only if the stored document is still the one this session loaded. It is an archive if there are members to store or there was an archive before, otherwise a pair.

The parent and its members can therefore never be stored apart, and an old archive is replaced in the same event. A cancel is honoured until the append. Every refused save discards the guest, so the next command starts from the stored document.

## Limits

- **Large documents:** a guest answer is capped at 8 MiB. By estimate a GIS map reaches that at about 2.7 MiB, because its members repeat its content. Such a map still opens. Edits of only the parent, such as adding a feature, are still saved and keep the stored members. Member edits and view-session actions (`View Run`) are refused, with an English and German message. Before, a view-session action saved the parent there.
- **More work per step:** opening a folder document adds one member read, and up to two more loads if stored members differ. Each save reads the members too. The cost has not been measured.
- **Archives that are already stale stay as they are.** Their members differ from what the guest derives, which looks the same as an import, so they are kept rather than dropped.

## Checks

- `repo stage test`: 22 tests in 3 files passed (`🏠️workspace/🧪️tests/🟦️.ts`, `📖️folder-pair/🧪️tests/crate-boundary.test.ts`, `🤝️client-journey/🟦️.test.ts`). The first includes the new test, which checks the 13 fixture cases (`members.csv`, `saves.csv`) against SQLite. It tests the rules in the fixture, not the Rust code.
- One independent read-only review of the Rust code found no compile errors. Its lint finding and three small logic faults are fixed; those fixes were not reviewed again. It also noted that members a guest derives differently on each load would be stored as if imported. Whether any guest does that was not checked.

## Cargo commands to run

Before landing, against the stage (from the repository root):

```bash
SEMIO_LANGUAGE=en repo stage cargo ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/MCP-FOLDER-MEMBER-PERSISTENCE/stage" --store=shared --configuration=prototype -- test -p semio-os-store-sync-native --lib folder_durability_tests
```

```bash
SEMIO_LANGUAGE=en repo stage cargo ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/MCP-FOLDER-MEMBER-PERSISTENCE/stage" --store=shared --configuration=prototype -- check -p semio-os-mcp-plugin-runtime -p semio-os-mcp-routing -p semio-os-mcp-workspace --lib
```

```bash
SEMIO_LANGUAGE=en repo stage cargo ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/MCP-FOLDER-MEMBER-PERSISTENCE/stage" --store=shared --configuration=prototype -- test -p semio-os-mcp-routing -p semio-os-mcp-workspace --lib
```

```bash
SEMIO_LANGUAGE=en repo stage cargo ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/MCP-FOLDER-MEMBER-PERSISTENCE/stage" --store=shared --configuration=prototype -- test -p semio-os-mcp --test folder_reopen
```

The durability tests need `SEMIO_TEST_ARTIFACT_DIR` set to a writable folder if the runner does not set it.

`semio-os-mcp-plugin-runtime`'s own lib tests are left out: they cannot compile in the live tree. `📂️documents-and-backbone/🧪️tests/🦀️.rs` uses `ArchiveLoadBudget` and `archive_has_owned_members`, which exist nowhere in the code. That was so before this change.

No automated test drives a real guest through the new load and save. Please check by hand after building:

1. Add a feature to a map, reopen: the feature is there, and the stored event is still a pair.
2. Edit only the map's `drawing`, reopen: the edit is there.
3. Add another feature, reopen: both are there.

## Follow-ups

- The guest should refresh derived members with fixed ids when their owner changes. Then the live `drawing` and `value` would be right without a reopen.
- Export the archive in pages, which would remove the 8 MiB limit.
- Restore or remove the missing `ArchiveLoadBudget` code and its tests.

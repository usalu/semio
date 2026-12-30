# 🔗️ Slice 9: native attach of a born products image, and the Windows writer

State: 23 Dec. Patch `9-native-attach.patch` (on top of slice 4). Rust not compiled.

Paths: `N` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`, `C` = `…/📦️budget/📥️opening/🏪️store/🔒️custody`, `cmd` = `N/🧹️cleanup/🎛️command/🟦️.ts`.

## What TypeScript proves, in order

The judge is the existing-only `remounting` open (`cmd:547`, `N/🧹️cleanup/🎛️command/🪫️unmounted/🟦️.ts:15`): it never creates, retires, relocates or repairs a publication. The Products read uses it (`opening/🏪️store/🟦️.ts:156`, `N/🌐️platform/🟦️.ts:54`).

| # | Step | Where |
| --- | --- | --- |
| 1 | no pending terminal retirement | `N/🌐️platform/🟦️.ts:60` |
| 2 | envelope, canonical bounded paths, ancestors are directories | `cmd:552` |
| 3 | shared image lease, funded retirement settled, look: mounted / inactive / absent | `cmd:552`, `cmd:415` |
| 4 | inactive: release, take the image exclusive; boot session and boot recovery | `cmd:415` |
| 5 | no pending publication; receipt schema, sizes, backing inode and size, ancestry, staged receipt | `cmd:415` |
| 6 | kernel inventory: complete, image not listed, nothing mounted below | `cmd:415` |
| 7 | mount folder: published inode and mode, same device as the backing, empty | `cmd:415`, `cmd:123` |
| 8 | the hosting volume honours owners | `cmd:128`, `N/🍎️image/👤️owners/🟦️.ts:33` |
| 9 | one machine-wide attach slot, bounded hold | `N/🍎️image/🚪️attach-admission/🟦️.ts` |
| 10 | StorageKit probe, `diskutil image attach`, `hdiutil` fallback, bounded retries | `N/🍎️image/🔗️attach/🟦️.ts:67` |
| 11 | volume markers; inventory lists the mount; the mount is verified | `cmd:128`, `cmd:415` |
| 12 | on failure the creator detaches what it attached (polite, busy retries, then force) | `cmd:128` onwards, `🏃️process/💿️image-detach/🟦️.ts` |

## What Rust already had

Attach and fallback commands, StorageKit probe and markers (`N/🍎️image/🔗️attach/🦀️.rs`), the check of a mounted image (`opening/🏪️store/🍎️mounted`), the committed boot ledger (`C/boot.rs`), exclusive lease transactions. Missing: steps 1, 3 to 9, 11 and 12 for an unmounted image.

## What this slice adds

`C/products_attach.rs`: steps 1 to 12 in Rust, the OS behind one small trait (`ImageHost`: run a tool, read the inventory, read the volume at a folder, name the gate directory, pause). The verdict on the observed facts is pure and shared with TypeScript (`C/products-attach.json`, schema beside it). The full proof can be brought over: every step is a read of files, of the kernel inventory or of the mount table, or the attach itself.

Where Rust is stricter or different (each one refuses more, or waits longer):

- Boot recovery is never run. No committed ledger for this boot: no build cache.
- Stray entries in the mount folder are not moved aside (`cmd:415` quarantines them), and a stranded or unmounted attachment of this image is not detached: both refuse.
- No sibling volume `semio-trim` is deleted after a refused attach.
- A staged funded receipt is refused, not verified.
- A cancelled attach is not killed at once: it gets the grace of the admission schema (5 s) to end, then everything it attached is detached. TypeScript kills the child at once.
- Event logs on the volume are not pruned at attach; only the two markers are ensured.
- The slot and the image lease are polled, not queued, so queued TypeScript waiters may be passed.

## What stays TypeScript

Birth, resize, repair, boot recovery, publication settlement, relocation, torn receivers, sweeps, every detach of an image Rust did not attach itself. The lease image is not attached natively: without it there is no lease namespace to hold the products lease in, and the line says so.

## Windows and Linux

TypeScript has no attach there: the store is a plain directory partition (`N/🔌️backends/🧬️schema/🔣️.json`, `directory-partition`). What Windows lacked was the boot session. TypeScript derives it from the boot time (`N/🌐️platform/🥾️boot/🩹️recovery/🕰️clock/🟦️.ts:40`, read by `NtQuerySystemInformation`, `🕰️clock/🪟️native/🟦️.ts`); `C/boot.rs` now does the same, and the platform gate is gone. No PowerShell fallback: without the system call there is no build cache. Not compiled or run on Windows; the fixtures of the custody tests are Unix only.

Linux keeps slice 4. Nothing is missing for the store; a `mounted` backend does not exist there.

## Checked and not checked

- `bun test C/🧪️tests/products-attach.test.ts`: 50 pass. It runs `attachNativeImageV1`, `planImageDetachV1` and the boot-time decoder for real. The judge cases go through a composition in the test that calls the TypeScript decision functions; the inline conditions of `cmd:415` are transcribed there, because no single TypeScript function holds them.
- `python3 -I C/🧪️tests/products-writer-oracle.py`: 15 cases, 4 messages, 12 attach reasons, 5 boot sessions agree.
- `check-undefined-names.ts` on the test: clean. `rustfmt --check` on the two new Rust files: clean (the slice 4 files were not rustfmt-clean before and were not reformatted).
- Not run: cargo, any image tool, Windows. `Cargo.lock` needs the new edge custody → `semio-framework-native-image-attach` (`cargo update --workspace --offline`).

A later attempt that finds the image listed keeps it when it is mounted whole at our place and detaches it otherwise (it was absent under the lease still held). The boot ledger is demanded inside `ensure`, before any look at the host.

Open risk: an attach killed at its hold bound may still finish after the LAST look. The next run then reads "already listed" and TypeScript's stranded recovery has to detach it.

## The one real attach test

`a_tiny_image_of_its_own_is_attached_adopted_late_and_rolled_back` (`C/🧪️tests/products_attach.rs`, macOS, ignored by default) creates a 32 MiB UDRW image of its own (the smallest the format allows) below a new folder, then: attach, write, read, detach; a first attach that is reported as timed out and shows up late; a cancelled attach.

```sh
mkdir -p /private/tmp/semio-attach-test
SEMIO_TEST_ARTIFACT_DIR=/private/tmp/semio-attach-test \
  cargo test -p semio-framework-repo-cache-custody --lib -- --ignored --nocapture a_tiny_image_of_its_own
```

It refuses to start without the variable or below `.cache` or `.l`. With `SEMIO_HOST_CAPACITY_DIRECTORY` unset it queues in the machine-wide attach slot, the only thing it touches outside that folder. It detaches only what the inventory lists for its own backing file, also after a panic; if it cannot, it prints the device and the path and keeps the folder.

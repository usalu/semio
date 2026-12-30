# Captured 36-photo archive: limits and original source custody

The captured archive is 8,764,628 bytes. The browser's current full archive response permits 8,388,576 bytes, and mounted folder ingress permits 8,388,608 bytes. The respective excesses are 376,052 and 376,020 bytes. These observations describe the capture, not a future capture that might omit an optional history head.

## Current authorities

- `🔌️plugin/⚛️reactor/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs` computes the ReadDocumentArchive maximum as the lesser of the archive schema maximum and the actor command maximum less 32. It calls bounded capture synchronously and returns an entire archive frame.
- `🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs` takes the command maximum from the guest/host answer ceiling. Rust and TypeScript in `🔨️modules/⏱️trace/🧮️memory` set this to 8,388,608 bytes. Pages are 4,096 bytes and `🎭️actor/📮️shard-client/📜️wire/🟦️.ts` limits commands to 2,048 pages. The same guest/host ceiling also governs host-answer assembly and its decoding allocation limit.
- `🔌️plugin/🧬️schema/📜️reactor.wit` carries command pages as byte lists; WIT does not itself impose an 8 MiB or 16 MiB constant.
- `🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs` sets its archive, parent pack, and SPR bounds independently to 8 MiB. Numbered intake uses original-effect funding, but experimental `📡️spr/🧵️channel/📦️archive/🛬️ingress/💰️admission/🦀️.rs` explicitly does not establish an enabled host-issued physical reservation through final ownership.
- The archive schema maximum is 80 MiB (`🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts` and `📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs`). This is format validation and does not authorize or reserve equivalent physical storage.
- The 4 MiB condition in `📡️spr/🧵️channel/📦️archive/🧭️reopen-route/🦀️.rs` selects a different route; it is not itself a universal archive ceiling. The captured Remodel archive has no members.
- Store bounded capture measures and encodes a history and final archive into owned contiguous values. A larger final byte limit alone neither bounds transient simultaneous copies nor proves concurrent instances have reserved memory. The 512 MiB guest linear-memory maximum is a global ceiling, not an exclusive archive allocation receipt.

16 MiB is arithmetically sufficient for this capture and below the format validation maximum. It is not established as a safe change: independent actor/host ceilings and mounted route must agree, and the actual original allocation, capture, transfer, hydration and retirement need funded lifetime authority. No bounds were changed.

## Bounded source proof

The Store's existing `OriginalHistorySource<T>` admits a generation-checked ledger read key with its original retirement issuer, obtains the retained root under paid effects, permits a fresh bounded borrow, and returns it to the same ledger slot before retiring the issuer. The regression `original_history_slot_feeds_bounded_spr_and_returns_the_same_owner` composes that actual owner with the existing `BorrowedProjectedOperation`, including short writes, denial, partial-output cancellation and exact original pointer return. It tests existing substrate and leaves the general archive route disabled; it does not yet implement document-level admission or establish a real application frontier.

The language-neutral fixture `history-spr-source.json` is checked by `🧪️history-spr-source-oracle.test.ts` against the independent TypeScript Pack encoder, protobufjs and SHA-256. The light governed oracle passed one test and four assertions. Native test execution is pending the shared compiler lane; no claim of native compilation or end-to-end save is made.

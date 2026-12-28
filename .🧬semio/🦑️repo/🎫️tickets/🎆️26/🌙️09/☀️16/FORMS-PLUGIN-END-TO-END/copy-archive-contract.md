# CopyDocumentArchive contract

The journey strict closure `20261227T004750632Z-27947-1v71s7` reported four errors because the authored TypeScript `AppCommandValue` in `🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts` omitted `CopyDocumentArchive`. This file is a maintained wire contract, not generated output. The native owner is `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📨️app-command/🦀️.rs`: the copy command carries a u64 sequence and the same `DocumentArchivePack` as load and merge. Rust's command encoder and decoder use tag 52, as do the existing TypeScript codec and archive host.

The existing cross-language fixture `🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📡️channel/🧲️document-archive-merge.json` states the exact copy bytes `3407020102010300`. The real TypeScript encoder and decoder matched those bytes in `20261227T005016121Z-38512-ru88g5`. The fixture is already used by the native and TypeScript channel codec tests; native execution was not started in this lane.

After checking that the variant was still absent, the only production change added its corresponding `{ seq: number; archive: DocumentArchivePack }` union member next to merge. No generator, generated file, tag, or runtime codec was changed. The coordinator owns the full strict-closure rerun.

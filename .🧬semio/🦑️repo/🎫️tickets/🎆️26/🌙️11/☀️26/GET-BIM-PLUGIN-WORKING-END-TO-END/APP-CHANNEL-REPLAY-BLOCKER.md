# App-channel replay activation blocker

Severity: High. The semio promotion run `20261229T135553408Z-25107-vdj43r` cannot complete its live TypeScript import closure while `🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage/client.ts` is absent. The facade imports and constructs `ReplayCoverageClient` and delegates `readDocumentReplayCoverage` to its `read` method; removing that wiring would remove an active feature without owner evidence.

The previously missing `📜️replay-coverage-wire/🟦️.ts` now exists in the live workspace and exports the envelope and reply codecs used by frame-codec. The replay coverage directory presently contains only its policy JSON. A search of managed `.cache` for the missing client path found no staged copy. The repository claim list identifies `store_replay_missing_source` as the active owner of the replay coverage policy, with the note “Verify and restore stable authored replay coverage wire codec”; related replay integration claims are active. This indicates concurrent owner work, but does not establish an exact client implementation or retirement route.

No production files were changed and no heavy job was started. Completion requires the owner-authored client and its matching integration to land, then a fresh import-closure verification; no replacement bytes or behavior were fabricated.

# Draft adoption protects the previous writer's custody

The current durable outbox reads an exact document-scope snapshot. It uses a nonwaiting, exclusive writer lock for each observed foreign writer and adopts only observed sequence, writer and edit identities that still match inside one IndexedDB transaction. An active writer's rows remain with it, and an append that arrives after the snapshot remains eligible for a later recovery turn. Current writers reject append, remove and adoption after close begins, drain previously admitted work and await writer-lock release.

If a runtime has no available writer-lock service and the scoped snapshot contains foreign drafts, the mounted worker preserves the drafts and reports that it cannot verify which tab owns them. The failure keeps the document from claiming saved status. English and German wording do not claim the drafts were lost. Successful writes or archive acknowledgements for the current edit do not clear this separate recovery state.

- The pre-change run `20261230T190943153Z-2959-m7er9b` reproduced missing-lock adoption, acquisition without a writer-lock callback, and current late append after close.
- The released predecessor and current source tests and mounted deferred outcome passed eight tests and 67 assertions in `20261230T191344748Z-12623-l8u18h`. The updated localized text and preserved document status passed again in `20261230T191433743Z-14431-ec8hhp`.
- Nineteen mounted outbox tests passed in `20261230T191344790Z-12624-zvzuna`, including live writer exclusion, competing adoption, offline replay, whole atomic import and exact draft deletion. Library-entry isolation passed under its own IndexedDB factory in `20261230T191344746Z-12625-f8auk5`.
- The live publisher check matched app channel 29 in `20261230T191138962Z-7512-yv02jh`.

The old installed worker is byte-for-byte unchanged. Direct-call tests show its closed writer still accepts late append and late remove, including removal of an already adopted row by scope and edit ID. The current writer's snapshot prevents taking a later predecessor append in the same adoption; it cannot fence the old worker's out-of-contract late removal. No real candidate open-tab browser run, cross-release edit ownership result or Pages receipt exists yet.

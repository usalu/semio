# DIN 18599 Fan Schedule Events

The optional per-zone schedule uses `changeZoneFanSchedule` with an explicit nullable `newFanSchedule`. The zone diff wraps the nullable value so a clear remains distinct from an untouched field. Editor writes accept an explicit null and translate the editor-only `generic` choice to null before operation decoding. Inverse operations restore the original optional value.

The language-neutral vectors in `fan-schedule-events-vectors.json` and the independent AJV verifier `fan-schedule-schema-check.cjs` validate all three schedule tokens, null, and rejection of the editor-only choice and a missing mutation value. The same verifier checks five wrapped diff values. Both sets passed on 2026-12-10.

Rust source tests cover set, clear by null or generic, undo, and operation text and binary round trips. `repo test-rust` was requested, but the repository capacity and metadata phase remained pending during this work; no Rust test result was obtained.

The existing PV monthly mutation leaf survived a replica overwrite, but its shared renewables patch and editor resolution had disappeared. They were restored using the existing `update-renewables` event, including nullable set/clear/undo representation and all diff wire facets. Two additional AJV PV diff vectors passed. The existing editor test covers add, replace and clear.

# Captured Runtime Entry Refusal

Root cause: the stdin loader published by `buildSourceClosureStdinLoaderV1` grew to 35297 bytes (the concurrent lazy snapshot reader, `streamCapturedSnapshotV1` and `capturedFileReaderV1`, is stringified into it) while the captured runtime entry transport schema still capped `arguments[1]` and `Policy.maximumLoaderBytes` at 32768. The closure's own `Policy.maximumLoaderBytes` is 65536, so the transport was an older, tighter, unjustified second bound. Violation: `/arguments/1 must contain at most 32768 character(s)`.

Fix: the transport bound equals the closure bound (65536), pinned by a law; the refusal `process.capture.entry-command-violation` (en/de) names the violated schema paths.

Law: `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧪️tests/loader-bound.json` (language-agnostic fixture, cross-checked with Ajv).

Observation: the concurrent edit in `🍞️bun/🟦️.ts` `redirectCapturedBuiltinReadsV1` holds `name.replace(/[.*+?^${}()|[\]\\]/g,"\\ const names=...")`, a mangled escape replacement that should be `"\\$&"`; it belongs to the other agent's in-progress work.

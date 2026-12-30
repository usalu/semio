# Replica status finding guidance

The live `.cache/f/health.json` recorded a `manifest-gap` finding whose English and German detail says the daemon queued the missing heads again at save and will retain them across a restart.

Native status now renders each finding in its requested language and adds confirmation guidance only for `publish-paused` and `apply-quarantined`, matching the TypeScript command. The existing generic localization is already neutral. The resilience schema description now also covers automatic recovery. Shared native/TypeScript fixture cases cover all three finding kinds in both languages and both test harnesses reject confirmation guidance on manifest-gap lines.

The first focused `repo test-file` remained in the host-capacity queue and was cancelled before starting.

## Verification follow-up

The TypeScript status path presents health only while a daemon is present. The synthetic health fixture therefore drives the TypeScript finding formatter directly and still drives the full native status fixture. Both localized renderings and the fixture schema passed in `20261229T131124673Z-90122-whacqi`. Native Rust syntax parsing passed in `20261229T131124648Z-90123-b01pxi`. The installed native binary still needs a successful rebuild or promotion before its status output reflects the source change.


# Post-native Layout staging preflight

## Canonical handoff

`stage-layout-after-native.mjs` is a bounded watcher, not a second native build. It accepts exactly:

```text
repo tools exec --light --language=en node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-after-native.mjs <native-run-id> <source-cut-root> <previous-guest-receipt-sha256>
```

It waits for the run record whose command contains `stage-layout-catalog.ts publish-layout-release-component`, requires exit code 0, then checks the newly published live guest at `.cache/b/p/m/browser/release/modules/📏️layout`:

* receipt hash differs from the supplied previous guest receipt;
* receipt `pluginId` is `layout` and `profile` is `release`;
* descriptor `executionProtocol.appChannelVersion` equals the source cut’s channel pin;
* `receipt.sourceTreeDigest === sources.sourceTreeDigest`;
* the exact Blank DSL source row hashes to the file in the supplied cut root.

Only after these checks does it invoke the canonical session publisher through `repo tools exec --light ... stage-layout-catalog.ts stage-layout-release-session` with `SEMIO_OFFLOAD=never`.

## Session command and capability inheritance

`stage-layout-catalog.ts` marks `stage-layout-release-session` as release mode, sets `SEMIO_PLUGIN_CATALOG` to `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`, then runs two owned commands in order:

```text
✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts generate
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📜️script.ts session layout
```

The registry `SessionScript` reads the required generated catalog projection and calls `stagePlaygroundSession`; it refuses when the selected playground lacks current compiled descriptors. The child is launched through the repository resource-provider wrapper and inherits the parent environment/cancellation signal. `SEMIO_OFFLOAD=never` keeps this local; it does not bypass descriptor, module, source, or channel checks.

## Confirmed risk and recovery

No current blocker is confirmed in the staging code. The key narrow risk is custody mismatch: the watcher verifies the published Layout receipt against `<source-cut-root>`, but the session publisher reads the generated catalog projection and live published component registry. If the native release writes a source-cut-only product root, or if generated catalog files are stale, `SessionScript` will refuse or produce a session whose descriptor/module rows fail later prepared-catalog parity. Recovery is to wait for the native run’s committed publication, then run `generate` followed by `session layout` with the same release environment; do not hand-copy a session or change `SEMIO_PLUGIN_CATALOG` to a stale receipt.

The watcher’s explicit new-receipt assertion is intentional: passing the old receipt would indicate that the native run did not publish the requested source cut. Its Blank source hash and channel-pin checks are the committed-pair proof before session generation. No process was launched or modified during this audit.

# Launcher Initialization Audit

The named-worker dispatch requires `SEMIO_FLEET_NATIVE_READER` to be an absolute path equal to `SEMIO_TOOL_REPO`; the launcher binds the native reader to its own executable. An unbound named-worker request is intentionally rejected and covered by the fleet-ranking test. Setting either variable independently or pointing both at an unverified executable would bypass the launcher contract rather than establish a supported route.

The fixed-storage owner explicitly refuses to move a foreign-mounted partition containing the executing runtime or the runtime store selected by `SEMIO_RUNTIME_CACHE`. Its error calls for reinstalling the launcher and a restart to clear the mount. The code defines `SEMIO_RUNTIME_CACHE` as a supported relocation of the launcher's runtime store, but an alternate installation would still require an admitted installation and storage space; neither has been demonstrated here. No mount, cache, installation or source was changed, and there is no evidence for a narrow source repair.

Sources: `🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts`, `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts`, and `🏗️native-build/💾️storage/🧱️fixed/🌱️birth/🟦️.ts`.

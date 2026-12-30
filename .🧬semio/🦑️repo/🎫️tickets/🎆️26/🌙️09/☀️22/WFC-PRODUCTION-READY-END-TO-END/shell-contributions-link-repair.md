# Shell contribution entry linkage

The WFC linker found two missing exports in live contribution refresh. Ten peer reads revealed no complete authored matching implementations. `appCommandInvocation` now returns the exact existing app-owned command wire and `encodeAppCommandInvocation` serializes that same object. `hostedContributionReceiversV1` selects ready mounted contributor instances by the same `${pluginId}:${instanceId}:` ownership prefix used by refresh retirement, resolves the loaded app as the existing input funnel does, and captures a lease invalidated by mount replacement, instance change or view-state change. It does not publish to unrelated or unresolved instances.

Changed product paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`:

- `🏛️ShellHost/📨️window-invocation/🟦️.ts`
- `🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts`
- `🛠️ShellHelpers/🧩️contributions/📨️command/🧪️tests/🟦️.test.ts`
- `🛠️ShellHelpers/🧩️contributions/📨️command/🧪️tests/🧫️hosted.json`

The fixture checks one eligible, one foreign, one unready and one unresolved app. SQLite independently selects the same receiver (20261227T073654214Z-16536-9gf6n4); Bun tests the real helpers, wire encoding and invalidated lease (2 passed, 20261227T073744274Z-18043-bdty7g). Actual WFC React distribution source linkage passed 2306 modules and zero problems (20261227T073637969Z-16209-8jmyc7). No full TypeScript typecheck, mounted browser acceptance or production build was run.

# Static Layout `boot.failed` diagnosis

## Confirmed protocol behavior

The host source pins `APP_CHANNEL_VERSION = 28` in `🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts`. `admitGuestChannelVersion(guest, host)` refuses every unequal pair with non-retryable `plugin.channel-mismatch`, before a single app frame. The same source says the host reads `reactor.channelVersion()` immediately after guest instantiation. The rehearsal used the old managed Layout guest channel 27 against host channel 28, so this mismatch is a sufficient and expected cause of startup failure.

The missing context-bridge response is not evidence that the bridge itself is broken: channel admission deliberately occurs before any frame/bridge response. The expected detailed framework fault is `plugin.channel-mismatch` with parameters `{guest:"27", host:"28"}`; the notice catalogue defines that code as “plugin built for app channel {guest}, app speaks {host} — rebuild the plugin.”

## Why the DOM only says `boot.failed`

`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/⏳️usable/🟦️.ts` treats `data-semio-os-error-detail` as an opaque detail and falls back to `boot.failed` whenever it contains no dotted fault token. Thus `Error: boot.failed` indicates the static shell’s generic catch/redaction path, not a distinct channel error. A correctly surfaced mismatch should have a detail containing `plugin.channel-mismatch` and the DOM observer would return that code.

## Distinguishing signals

- Confirm mismatch by reading the materialized guest’s `reactor.channelVersion()`/embedded guest descriptor: 27 versus host `APP_CHANNEL_VERSION` 28.
- A mismatch should produce a console/boot fault containing `plugin.channel-mismatch`, guest 27, host 28, and no context-frame response.
- If the guest reports 28 but DOM remains generic `boot.failed`, the failure is later in worker/bridge startup; inspect the first worker stderr/console exception and whether the shell ever sets `data-semio-os-ready`.

No additional source-confirmed missing startup owner was found. The primary actionable seam is the retained channel-27 guest: publish/materialize a channel-28 guest or use a channel-27 host; do not diagnose this rehearsal as a missing bridge response until that pair is aligned.

## Static error-chain ownership

The React shell's `🏛️ShellHost/🟦️.tsx` readiness effect already projects its `error` state into `data-semio-os-error-detail` (bounded to 400 characters) and sets the plugin id on `data-semio-os-error`. `boot/usable/🟦️.ts` then extracts a canonical dotted fault code from that detail. The static boot path therefore has no independent channel-admission defect to patch: preserving the actionable mismatch depends on the worker/guest startup owner converting the rejected admission fault into the React `error` state before ShellHost's effect runs. The closed rehearsal used an intentionally stale guest and did not provide evidence that this conversion was lost in an aligned pair. No source edit is made; the correct next proof is a 28/28 guest/host run and capture of `data-semio-os-error-detail`, console, and worker stderr.

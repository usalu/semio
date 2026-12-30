# Staffage production audit

- Video capability detection checks MediaRecorder MIME support but not canvas captureStream, requestFrame, or createImageBitmap. The recorder starts captureStream(0) and silently skips requestFrame if unavailable; a supposedly supported export can fail or contain no changing frames. See `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📤️downloads/🖼️raster/🟦️.ts:57` and `:73`. Test actual decoded duration and frame changes in Chromium, Firefox, and WebKit.
- Browser tests for label fit, idle overview, and stale-chunk recovery use Playwright Chromium only, with an optional Chromium channel; changing channels cannot test Firefox or WebKit. See `🌐️site/🧪️tests/🏷️label-fit/🟦️.ts:100`, `🌐️site/🧪️tests/🪟️idle-overview/🟦️.ts:67`, and `🌐️site/🧪️tests/🛟️stale-chunk/🟦️.ts:118` under Staffage. The label and idle suites can target a running site through `TEACHING_ARCHITECTURE_STAFFAGE_URL`; otherwise they serve the release output. They offer optional artifact directories via their documented environment variables.
- Persistence stores folded snapshots, not the event history, and reloads a whole state on a storage event. Concurrent tab writes can overwrite each other; after a failed write, a later storage event can replace volatile edits with the older durable snapshot. See `🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts` dispatch, watch, and #write.
- The site project exposes `@teaching/staffage-site:build`, `:test`, `:typecheck`, and `:dev` through repo; its release build produces static domain-root output and a CNAME for `staffage.semio-tech.com` (`🌐️site/🏗️builder/🌐️vite/🟦️.ts:162`, project `🌐️site/📦️packages/🟦️typescript/📋️project.json`). No publishing procedure was located in the inspected site sources. The build target alone does not establish a deployed release.

## Local Pages baseline browser smoke

Served the existing Pages checkout on loopback. `routes-probe.cjs` checked overview, all, Agave detail and playground on desktop and 390px mobile with Chromium and WebKit: sampled pages had no page errors, failed requests or document horizontal overflow. `actions-probe.cjs` downloaded Agave SVG, placed a Walking Commuter and verified it remained after reload in both engines and viewports. The initially blocked Agave link belongs to the inert, aria-hidden background all-assets pane; after navigating to All assets, the link opens successfully. The scripts use the installed Chrome and the Playwright WebKit runtime. Firefox runtime installation succeeded, but Firefox fails to launch with “Could not find profile folder,” including with ticket-local TMPDIR.

At 375×667, `mobile-access-probe.cjs` found no document horizontal overflow. The first 12 detail keyboard stops were sensible and visible, and sampled visible detail controls were at least 44px. Playground inputs measured 18px high and a checkbox 16px square; their surrounding label hit areas need inspection before calling them touch-target defects.

## Latest-source candidate

At 375 × 667, Agave detail and playground had no document horizontal overflow; sampled visible detail controls and the playground search input measured at least 44px high. On 390px mobile, Chromium and WebKit placed Walking Commuter, added a waypoint one metre ahead, exposed a five-second duration, switched to plan and downloaded a plan SVG. Keyboard waypoint movement and output geometry were not verified in this smoke.

## Static release candidate browser verification

At `http://127.0.0.1:18763/`, `waypoint-probe.cjs` passed in Chromium and WebKit on 390×844: both Walking Commuter and Cyclist selected moving clips, added a five-second path, moved the waypoint 0.1 m with ArrowRight, retained it across reload, and restored it from a copied link in a fresh context. At 2.5 seconds the plan SVG placed each at x=2.05 m with -42.274° rotation, matching the authored path. No page errors were recorded during those checks.

`video-probe.cjs` exported the Walking Commuter in MP4 and WebM with Chromium and WebKit. All four files decoded at 556×360 with distinct sampled frame hashes and durations of roughly 1.25–1.6 seconds. A WebKit run emitted a DWG WASM fetch access-control page error around the scripted reload between formats; repeating reproduced it, while a separate one-second-wait reload did not. The video exports succeeded; the reload-related error remains unisolated.

These are local browser checks, not a production deployment check. Playwright Firefox could not launch on this host because it reported that it could not find its temporary profile folder.

## Final optimized candidate

At `http://127.0.0.1:18764/`, the waypoint probe again passed for Walking Commuter and Cyclist in both Chromium and WebKit, including keyboard edit persistence, fresh-context shared-link restoration and midpoint plan SVG x/rotation assertions. In Chromium, the overview did not request `🟦️-DMBz_gMd.js` during the initial three seconds; opening Walking Commuter detail requested it, and choosing Goofy checked the style and set `st=goofy` with no page errors. In WebKit, a Walking Commuter DWG export after a 500 ms reload produced 14,700 bytes beginning `AC1024`, with no page errors. An immediate zero-delay reload interrupted the test navigation; the earlier intermittent fetch warning may be a navigation race, but its cause was not conclusively established.

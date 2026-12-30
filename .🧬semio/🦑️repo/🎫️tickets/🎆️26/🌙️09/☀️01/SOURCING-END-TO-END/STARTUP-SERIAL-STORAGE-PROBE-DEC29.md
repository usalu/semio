# Correction: native Sourcing publication path

The static pack boot discussed below is **not the current native Sourcing Pages route**. Sourcing is absent from that packer site registry; do not apply its IndexedDB overlap suggestion to this release without first establishing a route change.

The current `repo dev browser-site sourcing` uses `LocalSiteBuildScript` and the separate `🦑️repo/…/🎛️commands/🛠️dev/🌐️site/🟦️.ts:72–94` publisher over the held Vite artifact. The Sourcing metadata at `✏️s/🧑‍💻dev/🌐️sites/🔣️.json` declares no startup or on-demand roster. `🌐️site/📦️publication/🟦️.ts:146–182,543–560` adds preload hints for large core files beside the selected boot-plugin receipt; Sourcing does not disable that hint. It selects by boot plugin ID, not extension ID. Preload starts a fetch and does not itself wait before app import. The service worker asynchronously installs the HTML-referenced shell and Preview2 vendor scripts, not every core. The published `semio-site.json` is an ownership inventory here, not the separate packer split manifest.

The exact candidate must reveal its emitted Vite entry and preload roster, core byte sizes, and observed resource/worker timing. No concrete UI-unneeded eager payload was established: the previously observed large Sourcing core is the boot component needed to render Pool, so relabeling it on-demand merely shifts a required fetch without proving a gain. The older prototype measurement and generic packer tests do not establish native candidate behavior.

---

# Current Sourcing first-row startup trace — 29 December

One source-proven serial wait exists in the managed static Pages boot, though its contribution to the older prototype timing is unmeasured. `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🟦️.ts:52–65,169–194` waits for the IndexedDB open probe (up to 10 seconds) before `begin` creates entry `modulepreload` links and starts split-part download. Storage admission is required before application start; entry network preload itself does not depend on the probe result. `📦️pack/🟦️.ts:147–168,177–185` builds the actual manifest entries, marks eligible large non-on-demand cores startup, and installs this boot. The exact candidate must establish whether it has startup parts and how long its storage probe takes.

A narrow candidate improvement is to overlap eligible entry preload with the pending storage probe on supported, normal-memory devices, while still gating application import and part consumption on successful admission. Preserve unsupported-browser behavior, low-memory consent, retries and duplicate-link handling; preloading before admission introduces network side effects and must follow those policies. A focused fake-IDB test should hold the request open, prove preload starts while pending and entry import does not, then cover success, blocked/error, unsupported and low-memory paths. This does not justify removing storage checks or integrity and offline requirements.

The retained prototype reached first row in 14–17 seconds per task context; it used a different artifact/topology and no measurement here attributes that time to IndexedDB. The current component loading path compiles the gzip core on the worker with streaming and module caching, and first rendering no longer waits for contribution delivery. On the exact pinned candidate, collect the existing `pages-startup-probe.mjs` navigation, worker milestones and per-core compile/instantiate events alongside storage probe timing, response bytes and first row. Compare cold and warm runs with the same receipt and environment before attributing the large gap or changing compression/activation behavior. No browser, build or source edit was run.

## Implemented overlap

For a supported browser with startup parts and no low-memory consent requirement, the boot route queues entry modulepreloads while the IndexedDB probe is pending. Actual entry import and required part downloads still wait for successful storage. Low-memory devices wait for the user to continue, and unsupported browsers initiate no preload or storage probe. On storage failure or blocking the boot route removes its links, keeps the recovery screen and does not import the entry.

Four neutral cases reproduced the missing overlap. The seven new scenarios and all 25 existing boot tests passed with 115 assertions. JSDOM observed the real boot route and its preload DOM. The independent Bun module loader executed unique test entries only after the required gate. No production timer or cold start measurement has been collected.

The experiment was reverted after following the actual Sourcing native publication route. The neutral static-pack cases remain in this ticket. They do not measure or change the Sourcing release startup.

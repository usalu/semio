# 🪟️ Web shell of the wfc static site (27 December)

Scope: `OS/🧑‍💻dev/🌐️site`, `OS/🔌️plugin/…/📦️distribution/🗜️packed`, `✏️s/🧑‍💻dev/🎭️variants/🀄️wfc`. TypeScript, JSON and one PNG; no cargo, no Vite.
Served site at `:8791` = older build of 24 December. New pages were tried on a throwaway server (live renderers, served bundles).

## Found and changed (live tree)

| Fault | Change |
|---|---|
| No canonical address, no link preview | declaration fields `origin` and `card` (schema), `card.png` 1200 x 630 from the five pictures; canonical, Open Graph, Twitter card on start and editor pages |
| 404 page had the start page's title and was indexable | title "Page not found …" (en, de), `noindex`, no canonical |
| A failed download read "this version does not run in your browser" | second message "could not be downloaded, check the connection" (script load error, or offline) |
| Unsupported browser: editor page still said "loading, 57 MB" | progress lines hidden |
| Unsupported / cannot-save notice sat between heading and cards in plain text | moved to the top of `main`, framed |
| Manifest fetch offline or broken: untyped error, no notice at all | loader reports `network` / `corrupt` to the page, clears it on a later success |
| Cancel, Try again, Reload, back link looked like plain text | button border and 44 px height, link underlined |

Fixtures: `🌐️site/🧪️tests/🔣️.json` (`metadata`, `startupRecovery` with cause; the latter rows were consumed by no test before), `🗜️packed/🧪️tests/🔣️.json`
(`manifestFaults`). Third parties: ajv, jsdom.

## serve2

`site-shell.patch` (`cd ~/.cache/semio-wfc/serve2 && patch -p1 < …/site-shell.patch`; `--dry-run` passes; patched pages render). It also ports the live
pages' startup-failure screen, which `serve2` lacks, without the release asset routes. Binary, not in the patch:
`cp "<live>/✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/card.png" "<serve2>/✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/"` (needed: the declaration names it).

**Build with `SITE_SYNC=off` after patching.** `site-sync.sh` otherwise copies the live `🌐️site` and `🗜️packed` folders over `serve2`, and live has moved on:
- live publication imports `🚚️distribution/🌐️static-site/{📤️installation,📦️pack}`, live pages import `RUNTIME_ASSET_ROUTES_META`; `serve2` has neither;
- live loader and notice talk on a per-page channel and need the live shard worker source and renderer to pass the scope; `serve2`'s worker source
  passes none, so the download progress and cancel notice would stay silent.

## Seen in the browser

- Start page 1440 x 900, 768 x 1024, 375 x 812: light, dark, English, German, keyboard focus, no horizontal overflow; language choice survives reload.
- 404 page (`/404.html` old; unknown address with the new page); unsupported-browser notice on start and editor page (WebAssembly removed by a script).
- Failed bootstrap download: new message, Reload focusable. Failed core part (old loader): progress with bytes, then "could not be loaded" and "Try again".
- Editors boot: bitmap, wfc2d, wfc3d, grid2d. Core parts in Cache Storage (50 MB). Saving: "saved in this browser"; second tab: "also open in another tab, this tab follows".

## Only read, or covered by tests

- Example picker after reload: `ShellHost/🖼️shown-example` is wired in live and `serve2`; the served bundle does not contain it, so it needs the next build.
- No WebGL: `World3dHost` shows `WorldCanvasFaultNotice` and watches context loss. The 2D engine canvases (bitmap, graph) were not checked.
- Storage quota: documents report `quota-exceeded` in the band (earlier tests); a refused part cache is ignored, so the next visit downloads again.
- Second visit: parts come from Cache Storage; the compiled module is not cached by the browser (compiled from an unpacked stream, and the memory cap rewrites bytes). Unchanged; measured earlier as 4.0 s warm, 5.5 s cold.
- Styled notice button, offline manifest notice: tests only.

## Open, outside this scope

1. **Possible data loss, please check (store hydration).** Served build: open `/bitmap/` (picker "Blumen 24", flowers input), run "Löser ändern" with the shown
   values, wait for "saved", reload: another input picture (looks like the default rooms sample), "Kein Beispiel", band says saved. The kept archive
   (2478 bytes) holds `setActiveExample` and the refused no-op. Cause not examined.
2. Editor pages have no `main` landmark and no `h1` (shell).
3. wfc3d graph window: canvas 1 px high at 375 x 812 (known, needs the next core).
4. The served build logs thousands of `[actor] [TRACE]` lines per editor load.

## Handover (later on 27 December)

Another session now owns the layout, styling, pictures and 404 look (`🌐️site/📄️pages`, `🌐️site/🔣️.json`, the variants' `🌐️site` folders). No further edits there.
- `site-shell-loader.patch` = only the loader and notice part, independent of the redesign. `site-shell.patch` also holds the pages, texts, schema and
  publication as they were before the redesign; apply one of the two, not both.
- Behaviour the redesign has to keep (the site tests assert it): canonical and Open Graph from `origin`/`card`; 404 title and `noindex`;
  `data-site-failure="stopped|download"` messages; `data-site-progress` hidden in an unsupported browser; support notices above the cards; German texts impersonal.
- Last runs: site 44/44, packed 20/20, wfc variant 5/5 (before the German wording change, which the site run covers).

## Loading notice over a running editor, and reload retest (27 December, new `site-release` build)

**Cause:** the build's loader and notice talk on one channel for the whole origin, so every page shows every other page's load, and a page closed or left
mid-load never sends a last event: the notice stays frozen. Reproduced with the reported figures (58.7 / 71.9 MB, 350.6 / 697.6 MB). Not a second load in the
same page: a second activation (viewer) got the compiled modules seeded from the page (`seeded: true`, no compile, no event). Activations overlapping before the
first module is reported could still compile twice; not observed.

**Changed:** per-page scope (already live, now in the patch); every load has an id and holds a Web Lock, the notice drops a load whose lock comes free without a
last event; after the first opened program a later load is a small non-modal status at the side (failed: retry or dismiss); look drawn from the shell's theme tokens.
Packed tests 24/24, site 44/44. Real browser: side status, and removal after terminating the loading worker (new modules run inside the served editor).

`loading-notice.patch` applies to `serve2` as it is now (`--dry-run` passes): live loader, notice, texts, policy (`cacheReadMs`), and the worker naming in the
shard worker source and `runtime-singletons`. The shard worker and renderer were not rebuilt with it.

**Reload retest** (seed 19 to 4242; bitmap also "Change solver" with shown values): bitmap, grid2d, wfc3d all came back with picture, example name, seed 4242 and
history. The loss seen on the 24 December build did not reproduce. wfc3d's graph view comes back zoomed on one node (view only; "Slots: 5").

## Command list, form labels, saved band (27 December, `command-list.patch` for release 4)

All TypeScript (`🖱️ui/🌳️Tree`, `ShellHost/🗃️browser-documents`); nothing comes from the Rust side.
- **Names cut:** a described row truncated the name and kept 60 % for the description. Now the name is whole (wraps), the description takes the room left (at least
  10 characters, else the next line) and gives way first; hover shows it as tooltip, keyboard focus shows it whole below. Applies to every described tree row.
- **Form labels:** the live tree already has the one property-row rule (control below the label when both do not fit); the patch ports it to `serve2`.
- **Band:** always rendered with the same cells (an invisible place holder for "Forget saved copy"), so it no longer appears late; its list, questions and alerts
  open above it, out of the workspace's layout. A narrow screen where the buttons wrap now keeps those lines from the first paint.
- Tests: new `🌳️Tree/🧪️tests/🗜️described-rows` (real Chromium, en/de, widths 180 to 600, rest and focus), row-fit, text-flow, label wrap, row reuse, field labels
  and band state tests pass. Band component: 16 pass, 1 fails — "does not forget or reload when deleting the active copy…" expects a refusal that `remove()` in the
  source does not give (it reloads and deletes); left as is, another change in progress.
- Not seen in a running site (no build); the `serve2` patch passes `patch --dry-run` and parses, it was not type checked or run.

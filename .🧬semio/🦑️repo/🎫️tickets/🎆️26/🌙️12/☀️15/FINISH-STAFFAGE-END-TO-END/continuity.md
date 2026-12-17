# Drawing continuity and responsive layouts

The [local site](http://127.0.0.1:6072/#/) uses the existing 390 entries. The old first frame used the default pose, two figures per category, different scale and separate spacing. Loading the first model replaced the entire row, so later responses moved figures again. The ambient clock could also enter midway through a walk.

## What changed

- The builder measures frame zero of the default clip at the same 1:100 representation used by the live preview. The compact and full selections reserve their positions, scale, baseline and travel lanes before model downloads finish. Each figure retains its own drawing until its first SVG is ready. The static ink fades over 120 ms while the live clip holds its opening frame. Offscreen figures resume from the held time. Vehicles account for their initial root offset once.
- The standalone drawing previously shown above the home screen before application mount has been removed. The embedded SVG paths cover side, front and plan previews. This adds bytes to the initial document and avoids a separate drawing request or an intermediate displaced image. The simplified static lines can still differ in stroke and fill as the full drawing takes over.
- Footer labels align centrally within the height of the action chip. Card bodies reserve space for the footer once. Short tablet and desktop layouts give the hero and category rows their own minimum heights. Phones use a compact directory. The playground stacks its settings and workspace on small screens and gives the empty-state message an opaque surface. Long collection names wrap.
- Compare, Collections and Playground share a cancellable queue for the relevant assets. [The selection test](choices.mjs) opened Compare with one initial model and all 390 choices, changed the asset, saved a favorite as an 80-character collection at 280 px, and measured the heading. The collection page requested 72 model modules in that run.

## Checks

[The handoff test](continuity.mjs) intercepted model requests and deliberately reordered the responses. It verified that the 47 reserved positions at 1440 × 900 and 27 at 1280 × 590 stayed fixed. The first observed animated SVGs recorded zero clip time. No observed slot lost both its static and live drawing.

[The responsive check](sizes.mjs) measures control and heading overflow, footer fit, label centering and clearance above the footer. The original 691 × 609 example falls into the phone directory at CSS pixel scale. Checks at 768 and 800 pixels also exercise the two-column tablet design in the screenshot. The tests use Chrome with emulated viewports, local browser storage and English and German language settings. They sample screen sizes and do not establish pixel-perfect rendering in every browser or on physical devices.

The local release passed 100 tests in the grid, preview liveness, collection favorites, viewpoints, comparison and playground suites. Ten site tests and both TypeScript checks passed. The checked release reuses unchanged catalog payloads. Release verification found no missing or stale asset/style modules and resolved all 45 CSS resources. The module check kept 3D code outside the initial import graph.

[First visit](first.mjs) verified static drawings while model requests were blocked, then checked that the live desktop previews appeared. Chrome on loopback first sampled the drawings at 235 ms for 1280 × 590, 142 ms for 390 × 844 and 199 ms for 1440 × 900. These are local observations with intercepted requests, not network performance guarantees. [Plan regression](zoom.mjs) passed button, wheel, pinch, drag, reload, Fit and playground placement checks on the live release.

Several runs were interrupted by the host memory guard. The completed checks above ran in smaller groups. This follow-up did not rerun every unrelated suite. The local browser tab previously reported by the desktop was no longer present when checked. A page left open from an earlier release needs a reload.

The final layout run covered 31 page and size combinations in English with light mode and the same 31 in German with dark mode. All 62 passed. The sample includes the homepage, all assets, animal category, collections, comparison, playground and individual asset pages, with widths from 280 to 2560 CSS pixels.

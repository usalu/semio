# Layout cold-start cost audit

## Measured distinction

The approved 217-file Pages package contains large deferred assets:

| File | Installed bytes | Evidence of cold-start request |
| --- | ---: | --- |
| `🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin` | 8,757,072 | Present in the package; not in the recorded Chromium readiness total |
| `assets/chunk-Dfq8zfXY.js` | 7,296,662 | Present; not shown as a startup request in the recorded readiness evidence |
| `🔌️plugin-modules/📏️layout/semio_hub_layout_component.core.wasm.gz.bin` | 30,353,381 | Present; export/guest work is deferred in the recorded baseline |

`pages-release.md` records 4,354,802 response bytes across 59 resources by the time the editor painted. Therefore the three large files above cannot all be cold-start transfers. They are package footprint or later-demand costs, not confirmed initial-load costs. The HTML has one module entry (`/assets/entry-DlzZGB7Y.js`) and advertises “About 3 MB”; the measured 4.35 MB is the only supported cold-start transfer number in the retained evidence.

The font is nevertheless a real shared browser-support dependency: `GUESTSLIM_FONT_RELATIVE` and `guestSlimTypstFontSeed` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts` / `🔤️guestslim-fonts/🟦️.ts` stage it into every plugin-module root. The cache contract explicitly declares the font as a browser-support output. Removing or silently omitting it would break the receipt/provenance boundary.

## Runtime ownership and corrected optimization conclusion

The follow-up source trace rules out attributing this asset specifically to Layout compose, Preview, PDF, or SVG. The Layout application tree contains no `guestslim`, `typst`, or font-fetch reference. The asset is owned by generic browser materialization: `GUESTSLIM_FONT_RELATIVE` is declared in `.../plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts`, copied by `.../materialization/🔤️guestslim-fonts/🟦️.ts`, and `seedOwnedServeInstanceV1` in `🧰️framework/.../dev/♻️activation/🌐️serve/🟦️.ts` acquires the declared font artifact and passes `fontAsset` into `seedServeInstanceV1` for component staging. The shard worker lazily loads component Wasm through `createPackedCoreLoaderV1`; it has no font fetch. Thus page ResourceTiming cannot prove whether a worker/guest later opens the staged font, and the prior report must not claim that it was absent from cold start.

The smallest safe optimization is therefore not a Layout-only lazy route. Any reduction must be designed at the generic materialization boundary: retain the exact font receipt and serve-instance custody, then instrument/implement demand loading only if a guest contract explicitly requests the font. Removing it from Layout or from the shared support publication would violate the declared browser-support output and provenance checks.

Independent test: instrument both page and dedicated-worker responses (or the worker’s existing boot-download channel) at “editor painted”, rather than relying on page ResourceTiming. Record whether `guestslim-typst-fonts.bin` is opened before any text/export operation; then trigger text/export and verify any font request against the published SHA-256. A neutral fixture should assert that a missing font is refused only at the capability boundary that requests it, not by generic shell boot. This distinguishes a real cold-start win from merely hiding a shipped file.

No browser was launched and no product source was edited for this audit.

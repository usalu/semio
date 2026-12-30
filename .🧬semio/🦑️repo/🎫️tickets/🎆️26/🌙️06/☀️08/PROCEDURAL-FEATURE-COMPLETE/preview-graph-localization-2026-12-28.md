# Preview graph localization

The two built-in Procedural preview graphs now display concise German node captions and use the same locale-aware number formatter as their controls. Caption translation is scoped to the known variant, node ID and authored label; a changed or unknown authored caption is retained. The graph parser, IDs, wires, dimensions and evaluation are unchanged. English preserves the authored captions.

The language-neutral fixture `🧪️tests/🧫️fixtures/preview-locales.json` enumerates both examples, both locales, wire counts, decimal values and an authored fallback. The mounted React Testing Library/jsdom suite checks the real shipped example inputs, switches locale, compares wire paths and shape markup, edits the 3D radius and switches locale again without changing the edited geometry. It also checks changed and unknown caption fallback. The pre-change run had the two expected German-caption failures (`20261228T105200654Z-82433-5v32y2`); the final suite passed 37 tests (`20261228T105253444Z-94688-1jqo16`).

Changed product files: `🖼️preview/⚛️.tsx`, `🧪️tests/⚛️site.test.tsx`, and `🧪️tests/🧫️fixtures/preview-locales.json`, all under `🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site`. No packaged artifact, canonical build or browser was changed or launched. Font fit in an actual mobile browser remains unverified for this new source.

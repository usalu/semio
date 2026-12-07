# Layout Viewer canvas paint and pointer routing

## Page paint

Editor Windows changed Blueprint’s page and confirmed Preview’s page option stayed stable. The captured Preview comparison reported 24 changed pixels. All were in the first column of the last 24 rows, where the shell focus border changed. The new Editor comparison measures both canvas interiors with a one-pixel inset and retains the original thresholds. The saved browser captures produce 24 differences overall and zero in the interior.

Viewer accepted a change to the alternate page, then reported 11,023 differing pixels on return. A separate comparison reproduced exactly that count. Of these, 8,150 were within three pixels of the shell’s canvas edge, and 2,873 were in the Window Options overlay. The document region was identical. The Viewer journey now reads PNG bytes from the canvas backing store for all three states and retains the restored image even on a failed assertion. The six media-oracle tests passed, including the independent Sharp crop witness.

## Read-only Viewer input

The real Viewer camera journey emitted errors when React forwarded `canvasPointerMove` to `layout-view-preview`, which declares camera navigation but has no editing pointer actions. The three mounted shell window routes now pass the manifest’s resolved pointer roster to Canvas2dHost. A read-only host allocates no editing gesture lane and still handles local navigation and declared camera updates. The Layout Editor claims the three editing pointer actions for Blueprint, so Preview does not inherit them from the app roster.

Four neutral input-roster fixtures passed the production resolver and an independent Ajv check. The Layout Editor manifest passed pinned Rust 2021 syntax parsing. The rerun must confirm the complete Viewer camera journey and both page paint changes through the published runtime.

## Catalogue drag ownership

The same window input scope now controls both pointer actions and catalogue input. A mounted canvas accepts catalogue drag when that window declares the preview and retirement actions. Blueprint owns both actions. It can still submit the application-level Drop command through the exact addressed Blueprint surface. Editor Preview and Viewer Preview attach no catalogue pointer listeners or HTML drag handlers.

Five shared input vectors passed through the real manifest resolver and independent Ajv validation. Six TypeScript inputs and the Layout Editor manifest passed syntax checks. The managed mounted Canvas2d suite passed all 33 tests on source snapshot `4910c44da772`, including real pointer and HTML-drag events against a read-only window. Repo fell back to the local runner after the fleet content store returned HTTP 503.

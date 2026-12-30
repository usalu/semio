# R137 viewport: stationary selection while Pan is active

A stationary primary click or touch tap stops selecting geometry when the persistent Pan toggle is active. The toggle remains active after the drag. Users can pan and then tap a visible object, but nothing happens until Pan is turned off. The English/German note tells users to select a surface and describes dragging for movement; it does not say Pan disables stationary selection. This is a concrete behavior, while whether Pan was intended to suppress all selection is a product-policy question.

## Evidence and bounds

The ordinary source root is ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/. In viewport-input.ts, togglePan sets the persistent flag at 46–50; a primary pointerdown stores pan mode at 88–93; pointerup at 127–130 calls pick only when drag.pan is false, even when the pointer never moved. Middle button is separately marked moved at 92. Two-touch completion at 121–125 also explicitly marks the remaining gesture moved, so stationary primary selection can be permitted while preserving pinch suppression.

The Pan button invokes the toggle at app.ts:3388–3390. The localized instructions are at app.ts:45,162 and the button and focusable viewport are index.html:170,192. Other entity selection is available through the inspector; this is a viewport interaction issue, not a claim that keyboard users cannot select entities.

A small actual-source simulated-pointer execution used Node type stripping with only the unrelated zoom clamp import replaced; receipt 20261228T160928233Z-62095-6chkit. One mouse click with Pan off called pick; stationary primary mouse and touch taps after enabling Pan made no further calls (one pick total). This is not a browser or touch-device run, and does not establish a deliberate product intent. Existing focused Fit source test exercises Home and presets, and the culling browser test uses Pan but does not establish stationary-tap behavior.

## Narrow test and correction surface

Add a language-neutral input sequence for primary mouse and touch: toggle Pan, stationary down/up on visible geometry must pick once; movement beyond threshold must pan and not pick; middle button and a completed two-touch pinch must never pick; toggle off preserves existing orbit/click behavior. Exercise the real handler with a tiny fake canvas and also a real mobile/pointer browser case when permitted. A narrow candidate is to distinguish stationary primary selection from actual pan movement in viewport-input.ts:127–130, retaining explicit middle-button and multi-touch suppression and confirming modified-click semantics. This is a proposed change, not an applied fix.

Exact current SHA-256: viewport-input.ts 2a8836424ca7bf335edb9d6652b755d7735281db5e4861939cdfa113e0a50d5f; app.ts e6853c009185f0c604769c4eddb5ee216517a92128c4446bc9669770bd31aa4e; index.html d352dd1e7d52ddeb168e01dcefc000ffe6425a82f29a12e3724bd01f60c2cf72. No product files were changed.

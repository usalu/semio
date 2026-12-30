# Scoped engine current preflight

At inspection the canonical `.cache/b/p/m/browser/release/wasm-packages` contains exactly three package directories, containing the Surface, Editor and NodeGraph JS/Wasm bundles and artifact markers. No Puzzle or Flow package appears in that directory. This does not establish their true owner paths or prove a missing scoped prerequisite.

Play `🔨️modules/📦️site/🟦️.ts:68–69` requests the three renderer engines, and requests Puzzle only when selected targets contain plugin ID `puzzle`; Flow is requested only when the selected target variant is `flow` (`📦️release-jobs/🟦️.ts:22–25`, `🧩️runtime/🌊️flow/🟦️.ts`). The precise runtime-resolved programming roster and packed inclusion mode were not independently observed in this audit, so neither absent engine can be declared a blocker from this inventory.

The canonical `.cache/b/p/m/canvas/release` has guest canvas-fonts, compiler-fonts and icon-pack directories, and port canvas-fonts, compiler-fonts, emoji-fallback and icon-pack directories; each has an artifact marker and payload files. Existence is not a held-reader or freshness verdict, and no matching current successful Canvas producer receipt was established. No build or source edit was made.

Live exact module evaluation under SEMIO_PLAY_SITE=programming and release mode succeeded in 20261228T183218218Z-64405-8jcne9. The current authored runtime roster is exactly Architect. The bundle chooses both Flow and Puzzle false and uses the renderer engine facet. The absence of release package directories for Flow and Puzzle does not block this site. This evaluates the actual roster and selector without holding or bundling the renderer artifacts.

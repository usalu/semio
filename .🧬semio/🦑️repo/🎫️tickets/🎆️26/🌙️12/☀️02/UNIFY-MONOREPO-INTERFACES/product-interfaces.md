# Product interfaces

| Surface | Change | Verification |
| --- | --- | --- |
| Volleyball | Language and theme each have one control in settings. The home page offers the discipline choices and a separate quick start. Each section description is part of its link. The phone tabs link to Systems while the header links home. The footer appears only for a storage warning. | Chromium opened all eight pages and an active match at 390 × 844, 844 × 390, 820 × 1180 and 1440 × 900. All four viewport journeys passed. Accessibility and locale checks passed 374 cases. Four extended cases were skipped in that run. |
| Course, including Architecture and Technology | The heading links open collection, assignment, leaderboard, badge and settings cards. Their press-and-hold previews remain available. Assignment downloads and quiz actions have their own controls. Opening settings removes the second language switch from the navbar. | All 112 home-grid and navigation checks passed. |
| Presentation, including Mit Bestand slides | Reveal sizes to its host width and tracks the visible viewport height on mobile. Authored slide geometry stays intact. | All eight rendering checks passed. |
| Play and Mit Bestand Demonstrator | Each app card has one accessible opening action with a full-card preview target. Play taglines wrap. The 150-app catalogue uses three, four, six or eight columns as space permits. Both landings show one card at a time in narrow windows, including with a mouse or keyboard. | All 205 layered grid geometry tests passed, including three checks for 150 cards. Chromium rendered both production card components at 320 × 568, 844 × 390, 820 × 1180 and 1440 × 900. Each card had one named action, opened by keyboard, and stayed inside the viewport. The full shell acceptance targets stopped before browser startup. |
| Leutwiler | The project produces a paper and formal proofs. | Source inventory found no interactive product surface. |

The browser checks used the actual local Volleyball development entry. Its production browser target spent over ten minutes replanning the repository graph and was cancelled. The saved external article in the Mit Bestand presentation is an archived source. The Energy clip authoring scene has a fixed video canvas.

## Full Play and Demonstrator shell journeys

The existing `test-e2e` targets for Play and Demonstrator require their own `serve-e2e` receipts. Neither product had its `dist/♻️activation/prototype` output. Play prepares 44 OS variants. Demonstrator prepares nine variants and four WebAssembly targets.

The local Play configuration failed to load `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎮️playgrounds/🟦️.ts`. The Demonstrator configuration failed to load `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🧩️plugins/🟦️.ts`. Both files were absent.

The combined acceptance target waited over five minutes for a project graph worker. The catalogue generation target also waited for host capacity. The host memory warden terminated an independent read-only catalogue render at 858 MB. The queued commands were cancelled before either browser journey began.

## Files

- `♻️mit-bestand/🧺️demonstrator/⚛️demonstrator-card.tsx`
- `♻️mit-bestand/🧺️demonstrator/🟦️.tsx`
- `♻️mit-bestand/🧺️demonstrator/🔨️modules/🌐️locale/🔣️.json`
- `♻️mit-bestand/🧺️demonstrator/🧪️tests/🎭️acceptance/🟦️.ts`
- `♻️mit-bestand/🧺️demonstrator/🧪️tests/🎭️acceptance/🧭️behaviours/🎭️.ts`
- `🏢️semio-tech/🎡️play/⚛️play-card.tsx`
- `🏢️semio-tech/🎡️play/🏠️play-landing.tsx`
- `🏢️semio-tech/🎡️play/🪧️brand.ts`
- `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🟦️.ts`
- `🎓️teaching/🏐️volleyball/🌐️site/🎨️.css`
- `🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🏠️home/🟦️.tsx`
- `🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/📚️app/🟦️.tsx`
- `🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🌐️i18n/🔠️english/🧱️core.ts`
- `🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🌐️i18n/🔡️german/🧱️core.ts`
- `🎓️teaching/🏐️volleyball/🌐️site/🧪️tests/♿️accessibility/🥒️.feature`
- `🎓️teaching/🏐️volleyball/🌐️site/🧪️tests/♿️accessibility/🟦️.ts`
- `🎓️teaching/🏐️volleyball/🌐️site/🧪️tests/🌐️i18n/🟦️.ts`
- `🎓️teaching/🏐️volleyball/🌐️site/🧪️tests/📱️viewports/🟦️.ts`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🎛️preferences/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🏅️badges/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🏆️leaderboard/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🏠️home/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/📚️app/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/📝️assignments/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🪟️chrome/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧫️fixtures/🏠️home-grid/🔣️.json`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🏠️home-grid/🔶️replays-language-agnostic-hierarchy/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🏠️home-grid/🔸️opens-page-step-front/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🏠️home-grid/🟠️zooms-hovered-topic-pans/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🚏️navigation/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🚶️journey-and-tabs/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🛠️home-grid-kit/🟦️.tsx`
- `🧰️framework/🛍️products/📚️course/🧪️tests/🧰️learner-journey-kit/🟦️.tsx`
- `🧰️framework/🛍️products/🎤️presentation/🎯️targets/⚛️react/🔨️modules/🎞️deck/🟦️.tsx`
- `🧰️framework/🛍️products/🎤️presentation/🧪️tests/🖼️deck-rendering/🥒️.feature`
- `🧰️framework/🛍️products/🎤️presentation/🧪️tests/🖼️deck-rendering/🟦️.tsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/product-browser.mjs`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/product-cards.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🥞️layered-overview-geometry/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🥞️layered-overview-geometry/🧪️tests/🔬️unit/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🥞️layered-overview/🔣️.json`

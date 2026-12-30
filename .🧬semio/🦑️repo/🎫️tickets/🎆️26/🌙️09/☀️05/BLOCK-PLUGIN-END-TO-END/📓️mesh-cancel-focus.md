# Mesh loading recovery focus

In the mounted `WorldMeshAsset`/`WorldMeshLoadingPane` Suspense route, activating the focused cancel button removed it and moved keyboard focus to the document body rather than the newly shown resume action. Run `20261230T075055381Z-21701-8od6xy` reproduced the issue in English and German. The pane now moves focus to Resume only after the focused Cancel has disappeared and cancellation is shown; it does not move an unrelated focused element. The existing source acquisition/release path is unchanged.

The neutral `🔣️resume.json` fixture supplies EN/DE action labels; `dom-accessibility-api` independently checks the recovery button role and accessible name. Tests also cover an unfocused cancellation and focus moved elsewhere while cancellation is delayed. Repository-owned renderer run `20261230T075223254Z-43392-21ap2p` passed 5/5. These are JSDOM mounted-component tests, not a real assistive-technology or browser session.

## Resume transition

The complementary focused Resume action likewise lost focus when it disappeared and a cancellable loading state returned; red run `20261230T075350655Z-63695-xn5o10` reproduced it in EN/DE. The pane now transfers focus to the remounted Cancel only when Resume was focused, cancellation is actually offered, and focus has not moved elsewhere. A delayed-resume regression checks that user-moved focus is not reclaimed. Final renderer run `20261230T075427625Z-79492-cqow2v` passed 6/6. Sources without a cancellable loading action do not receive a fabricated focus target.

# Archive Close Frontier

The plugin close ladder could refuse an uncovered frontier during demand quotation before reaching its existing step that clears a retained command scope once no original command source remains pending. The uncovered quotation now admits the handoff in exactly that condition. This resolves the quotation/step deadlock; the observed archive refusal has not yet been proven to have this specific blocker and requires browser replay. No build was run here.

The existing refusal now reports which close rung and phase refused using static messages. Both 2D and 3D archive replay reproduce the original error. A focused native regression has not yet been run; browser replay after rebuild is needed to distinguish the remaining frontier if any.

## Exact lifecycle witness

The browser control on diagnostic digest `e7d2bc02ea58e36d5ebc8bb9e6508d7bb5ac1cce5e2391ee6171faf34dfcce73` captured the predecessor-start mark for FEM instance 1 and no matching lifecycle-retired mark. The replacement document still solved and remained editable. The old actor's reservation refusal was surfaced twice. The strict replay checks the matching instance identity, so a successful successor cannot mask an incomplete predecessor retirement.

The terminal command scope now receives its own byte quote and funded step after its command source drains. Detached typed-operation indexes receive a separate quote and release one slot per step. Normal inline completion and original typed-source cancellation release their own exact reservations.

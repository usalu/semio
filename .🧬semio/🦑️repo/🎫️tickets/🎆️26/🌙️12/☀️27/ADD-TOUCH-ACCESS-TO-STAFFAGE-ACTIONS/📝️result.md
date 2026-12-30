# Touch access to actions

The selected planar placement exposes a compact sticky action control; selecting a waypoint exposes its action control beside it. Waypoint targets are 44 pixels, and a tap does not commit an unchanged path. The selected 3D placement exposes the same actions in the wrapping camera bar. Escape restores focus to the invoking control. Controls appear only with a selection and reuse the shared viewport-clamped menu.

Nine focused tests pass across planar interaction and a mocked 3D viewer, including touch pointer selection, removal, keyboard focus restoration and the empty selection case. The project TypeScript compiler reports no errors in the changed files, although unrelated workspace errors remain. No browser surface was available for visual or physical-device validation.

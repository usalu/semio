# Tree template drag fixture

The managed Vitest Tree drag suite reproduced the reported error before changes: six passed and `template drag ghosts only its owning tree and retires on drag end` failed at `beginWindowTemplateDrag`, whose owner argument was omitted. The implementation in `🎨️Canvas/🪟️template-drag/🟦️.ts` requires a shell owner object and stores each active transfer in a WeakMap keyed by that owner. The two template palette controller calls and the end call in the same fixture also omitted that required owner.

The Tree fixture now supplies distinct explicit palette, keyboard and outside owners. It checks session creation and retirement and owner isolation as well as native and pointer ghost transitions. The production API and Tree implementation were not changed. The same managed Vitest configuration now passes all seven cases. This is a jsdom fixture, not a browser end-to-end gesture proof.

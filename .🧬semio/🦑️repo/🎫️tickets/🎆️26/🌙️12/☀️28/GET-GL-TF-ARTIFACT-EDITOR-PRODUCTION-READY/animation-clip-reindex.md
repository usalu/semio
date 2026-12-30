# Animation playback when clips are inserted or deleted

The glTF renderer receives positional animation IDs. Before this change, deleting an earlier clip could move every later clip to a different ID while the viewport kept playing the old position. Deleting the selected clip could start drawing another clip at the previous clip's playhead.

When the clip count changes, playback now keeps the previous clip only if its name and all target, interpolation and sample data match exactly one playable clip in each version of the list. A proven match keeps its current time and play or pause state. A missing or ambiguous match returns the viewport to the rest pose. Editing keyframes within the same clip count continues to use the current clip ID. The comparison runs when the list count changes and does not run on the animation clock.

All six initial regressions failed before the fix. The neutral fixture now covers seven cases, including conflicting names, identical clips and a paused pose. It passes through the production rig reader and playback store. A Three.js AnimationMixer independently computes the expected node translation for the production pose evaluator. The mounted world rig also verifies the real animation picker, playhead and drawn instance transform through an earlier clip deletion and deletion of the active clip. The Bun rig, pose and stage run passed 41 tests. The mounted transport, rig and concurrent viewport run passed 21 tests.

The full current-source packed browser run and Pages staging are still waiting for the release candidate.

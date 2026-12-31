# Draw offscreen software effect refinement

Before this change an exact software filter could continue running for a child effect after its parent moved out of view. A native-filtered parent could also retain a preliminary child bitmap indefinitely if the child's task was dropped without invalidating the parent.

Draw now cancels unfinished child filters when neither their scope nor an ancestor is visible. It invalidates affected parent bitmaps so returning to that part of the drawing can build the exact effect again. Completed bitmaps remain governed by the existing offscreen cache budget.

The neutral regression covers a software parent and child, and a native-filtered parent with a software child. The fake timer scheduler independently measured one outstanding task after moving away in both pre-fix cases in `20261230T163123925Z-36086-y55p6g`. Both now reach zero, and returning schedules the required filters again. All 14 viewport effect tests passed in `20261230T163158561Z-46216-t7fsl6`, and all 75 Canvas2d tests passed in `20261230T163158209Z-46217-g0aqeq`.

The managed build and native scene test still await machine memory. Production browser verification and installation remain pending.

# Live Examples and World3d QA

The shared Examples component was freshly bundled with the authored stylesheet and exercised at 320px. The existing managed Chromium and WebKit keyboard and touch cases passed 4/4: selected mark, compact viewport, keyboard selection and Escape focus, touch selection, and supersede owner retirement. This mounts a real shared component with neutral data, not a released Remodel site.

The existing mounted World3dHost keyboard regression failed before repair: a bound ArrowLeft was captured as a selection nudge and did not reach the editor. The helper `worldNudgeKeyV1` remained present but the live host no longer called it. Restoring that existing guard makes the mounted test pass: bound chord reaches the editor, an unbound selected arrow nudges, and a passive selection does not nudge. Test uses JSDOM with Three/WebGL components isolated. Live World3dHost SHA-256 after repair: `4d523cd59ee443635b564f9d61ad4caa1d8a1014823de5886cce9231e4528fc1`.

The existing managed Chromium World3d picture fixture mounted but timed out after five seconds waiting for the visible model draw receipt. This is not a successful preview proof, and its cause was not established in this check. No candidate or historical site was opened, and no native build ran.

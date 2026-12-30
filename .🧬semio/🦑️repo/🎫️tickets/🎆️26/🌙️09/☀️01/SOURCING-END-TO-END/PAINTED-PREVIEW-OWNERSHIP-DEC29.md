# Painted preview ownership

The active Details producer owns a singleton row and selected photo, but the retained UI component contract has no typed invisible capture target. Its text data attributes serve packed payloads, and an ordinary action would not authenticate a renderer-owned pose. No capture declaration or control was fabricated. A complete declaration requires coordinated native fixed-budget component fields and patch/projection, retained TypeScript wire decoding, and a mounted exact owner/interaction binding; the dedicated worker and guest lanes are also absent.

The mounted World3d preview did have a separate readiness defect. Its painted probe counted `useFrame` callbacks before Three rendered, allowing three skipped or failed frames to mark a preview painted. It now counts only three distinct frame ticks each followed by a default-target scene render; offscreen renders and repeated screen renders in one tick do not advance readiness. The pre-existing scene callback and independent observers are preserved. Ambient occlusion and the painted probe use a shared removable observer owner, so disabling occlusion cannot detach the still-mounted probe.

The mounted React and Three.js regression and existing ambient-occlusion suite passed 6 tests. The neutral observer fixture, independently schema checked by Ajv and driven by Three Scene, passed with 9 assertions including both retirement orders and duplicate callbacks. Existing last-picture tests passed 17, and current-view owner tests passed 11 with 52 assertions. No GPU, browser, or native run was performed.


## Curved projection follow-through

Curvilinear projection renders the world into an offscreen target, then presents a different quad scene. Default-target world-scene callbacks therefore never prove that path. The actual projection pass now reports presentation to its same mounted World3d owner only after the screen quad render returns; failure in either draw produces no readiness signal, and the world-target failure restores the default target. Curved presentation does not produce a perspective-camera capture. The pass also disposes its owned screen-quad geometry on retirement.

The actual curvilinear pass and painted probe were mounted with Three scenes and a fake renderer. A neutral Ajv-validated sequence covers world failure, screen failure, three successful frames, and quad disposal. The combined projection/painted/ambient-occlusion suite passed 7 tests. It does not establish a GPU or browser presentation.

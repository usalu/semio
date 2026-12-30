# Sourcing viewport controls and mounted World3d verification

The shared tool-run trace and the missing surface control stack again resolve in the browser import graph. The 13:47 scan resolved 2,454 modules with zero missing imports or exports. The real mounted tool-run trace also needed its React state hook import, which the trace data suite did not exercise.

The viewport keeps the same terrain controls, rig fault and feedback across rig removal. Compute progress and cancellation remain available without WebGL. The viewport excludes controls from its pointer-capture focus transfer and preserves the terrain dock when a rig toolbar is mounted. The dock uses at most half the viewport on narrow surfaces, capped at 18 rem. Existing control scroll regions, keyboard focus and localized actions stay available.

The mounted suite now models the WebGL capability boundary explicitly, and its context-menu fixture retires the portal. The new isolated regression reproduced a neighboring shell's popup blocking Escape. World3d now asks the existing shell input owner to determine popup precedence. A popup in the drawing's shell still receives precedence.

The complete mounted World3d component suite passed all 41 cases at 13:53 UTC. The existing independent trace data suite passed 8 cases and 144,813 assertions. PostCSS verified five declarations and direct-child conditions from the actual Tailwind build. Real Chromium layout remains part of candidate verification.

The shared renderer matrix initially had four modelling failures after its jsdom WebGL availability seam disappeared from the modelling file. The failing DOM showed the real unavailable notice. The focused file now explicitly models capability alongside its existing renderer-free canvas. All 48 modelling cases passed, then the five-file shared matrix passed all 69 cases. Production capability detection is exercised separately, including the mounted fallback case above.

The current World3d engine moved drop celebration into the mounted surface owner's store. Its TypeScript package facade was still exporting the two retired global helpers. The facade now exports the actual scoped store constructor, without a second global implementation. Both focused celebration cases passed through the registered host suite, and the live browser linker resolved 2,458 modules with no errors. Shared trace palette and cursor scope work is recorded by the trace owner.

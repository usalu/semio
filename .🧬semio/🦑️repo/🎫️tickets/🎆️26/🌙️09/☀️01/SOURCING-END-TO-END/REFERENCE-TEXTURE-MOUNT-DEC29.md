# World reference texture activity mount

The active 3D host mounted the reference layer without its activity callback. The existing aggregate status view was not mounted anywhere. The layer already aborts and retires loads, disposes late textures, and scopes its rendered media to its current source.

The layer now includes the source with each notification. The host keeps activities by viewport and visible reference identity, mounts a live region inside the actual canvas overlay, and exposes a separate localized cancel, resume, or retry button for each reference. Stable callbacks avoid restarting loads on ordinary renders. Source replacement, hiding, reintroduction, and viewport changes retire visible notices.

The language-neutral `world-reference-mounted-dec29.json` supplies the mounted regression. The existing jsdom suite uses React Testing Library and the actual R3F reference component with its media loader and scene primitives controlled. The regression checks independent cancellation, failed-load retry, replacement and late texture disposal, source/viewport retirement, hiding and reintroduction, English and German labels. The pre-change run failed at the missing mounted hook; the final run passed 23 tests. No Chromium, native build, or GPU rendering was run.

# Programming browser asset projection

Play now selects a browser-media projection of the existing shared asset copy only for SEMIO_PLAY_SITE=programming. It keeps web media including SVG cursors, GLB/glTF and binary sidecars, images, fonts and video, and excludes authoring .3dm and package metadata. Other Play builds keep the existing policy; directory pruning and symlink protection remain in effect.

A neutral case matrix and the real build-plugin copy passed the focused Vitest run (20261228T195157721Z-53704-h9ebx4), covering Programming versus ordinary Play, cursor SVG, generated GLB, fonts, .3dm, package.json and test-directory exclusion. The temporary generated tree was removed. No cohort rebuild or content-gate run was performed here; those remain necessary to establish the actual package.

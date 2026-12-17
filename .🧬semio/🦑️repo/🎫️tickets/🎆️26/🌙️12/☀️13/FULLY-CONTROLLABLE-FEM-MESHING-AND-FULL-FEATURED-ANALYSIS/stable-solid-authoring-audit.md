# Stable Mount And Solid Authoring

Fresh Chromium mounts passed 2D on port 6097 and 3D on 6098, both with component receipt `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`. The existing 3D solid harness now accepts `--properties-only`, leaving its full edge/vertex path intact for a newer candidate. That stable run created an arbitrary footprint with a hole, changed axis, base, height, layers and mesh size while checking the footprint, and verified Delete, same-ID Undo and Redo.

The 2D region-thickness harness was pinned to the same receipt and stopped before editing because the stable Inspector did not expose the expected exact spinbutton. This is a baseline limitation; the newer candidate remains untested. No production source changed.

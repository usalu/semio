# Skinned instance raster verification

The ticket-only browser harness uses the rotation and translation from the neutral instance-offset skin fixture. It renders a posed production rig-stage triangle and an independently constructed Three.js SkinnedMesh reference to the same WebGL canvas and compares the pixel masks. It exercises both four-influence and extended texture-backed draws and checks the GL error and the selected shader.

A single 1 GB, one-core capacity request was submitted as run `20270101T045552421Z-90850-uxqd85` (session 68719). It is waiting for host capacity. No raster result is available yet; neither the comparison nor its shader assertion has been verified.

The updated script covers four weights, 12 weights in a regular texture and 12 weights in an array texture. The 12-weight cases include nonzero influences beyond the first four slots. The three shader-variant harnesses bundled successfully in run `20270101T050735350Z-49956-dryrwy`. The exact GPU run record remains `20270101T045552421Z-90850-uxqd85`; host capacity was still pending at 05:10 UTC. The bundle phase validates the harness source graph. The Chromium pixel verdict remains pending.

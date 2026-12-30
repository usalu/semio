# 2D linear drag recovery

An invalid intermediate target or group position previously aborted the held gesture, so moving back to a valid position required a new press. During an invalid move, the command now retains the last valid transient position and republishes its guarded leaf against the current compatible plan. The solver continues to receive that valid hold. A stale curve/selected element, an invalid last valid position after a peer edit, or an invalid release still aborts and clears the gesture.

A neutral fixture and Rust unit test cover valid → degenerate → valid vertex movement and a stale curve. An independent JavaScript polyline calculation confirmed the fixture. The retained gesture slot, live solver, Store and mounted pointer interaction were not exercised in native tests.

# Multi-Axis Joint Mapping

Staffage composes intrinsic ZYX offsets with independently bounded twist, spread and swing. Swing–twist spherical limits couple those angles and could clamp valid coffee and signing thumb motion. `euler-zyx` is an explicit neutral joint whose bounds are x/y/z intrinsic angle ranges; generic spherical joints retain their swing–twist semantics.

A quaternion has two ordinary ZYX representations. The evaluator selects a representation within the authored bounds if possible, with multiples of a full turn chosen per axis. At gimbal lock, roll and yaw share one degree of freedom; the evaluator intersects their allowed intervals and selects a feasible pair. Only when no candidate fits are the angles clamped and a joint-limit finding reported.

The language-neutral joint vectors are checked against Three.js quaternions, including coupled twist and swing, the second Euler branch, gimbal lock and an out-of-range case. An independent coffee and signing replay passed all interior frames of four clips: 41,154 bone matrices, largest error 2.06e-15, no warnings. The Staffage live-breath test also passed after the separate sampling fix.

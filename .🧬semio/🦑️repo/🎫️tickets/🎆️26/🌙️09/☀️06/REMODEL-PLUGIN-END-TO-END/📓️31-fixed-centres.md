# Fixed camera centres

The editor stored position-only constraints in frame priors, but the reconstruction session never passed them to the engine. The run now attaches a pose prior to the accepted frame by its asset ID and by `FrameCapture::entity(stream ordinal, frame index)`; rejected frames do not attach one. Checkpoint identity includes each frame asset ID, its pose prior and scene placement. This preserves mixed-stream identities when indices repeat and invalidates a checkpoint after edits.

Fixed-centre inputs now align the entire sparse reconstruction, cameras and points together, using translation where it fits or the existing similarity estimator. Every accepted fixed centre must register and be within 1 mm in world coordinates of its prior after placement. Incompatible, missing, or partial fixed-rotation constraints fault with an English/German diagnostic rather than changing camera centres independently. A single fixed centre alone does not establish metric scale. All-photo fixed position and rotation continue to use known-camera triangulation. Automatic ground placement is skipped when fixed centres define the frame.

The language-neutral fixtures cover two streams sharing index 0, one centre, three translated centres, three rotated/scaled centres, and an incompatible triangle. A Three.js oracle independently checked the expected transforms and geometric incompatibility. Rust tests were added for prior binding, checkpoint changes, global movement of cameras and points, missing anchors, and world-scale tolerance; they have not run yet. The initial candidate compilation found a sibling visibility error, fixed by making the engine failure field `pub(super)`; the coordinator will rebuild.

This is a gauge alignment of an already solved reconstruction, not constrained bundle adjustment. If fixed centres cannot be met by one similarity to 1 mm, the operation refuses. The user-specified test is still required on the rebuilt candidate.

A small standalone Rust harness compiled the actual alignment helper and passed the one-centre, common-translation and incompatible fixtures; its similarity fallback was stubbed and therefore was not validated by that harness. The independent Three.js oracle validated the rotated/scaled fixture, but only the integrated engine test can validate the actual similarity solver.

A follow-on guard counts every non-excluded input frame with a fixed centre and requires it to survive frame admission. An anchored frame lost to stride, blur or still-frame replacement therefore faults instead of disappearing from the constraints. Candidate 33 was already compiled before this guard and does not include it.

A separate small Rust harness compiled the actual requested-anchor counting function and passed the two-stream fixture and an exclusion case. The live follow-on also has an unrun integration test that checks a fixed frame skipped by sampling faults; candidate 33 lacks that admission guard.

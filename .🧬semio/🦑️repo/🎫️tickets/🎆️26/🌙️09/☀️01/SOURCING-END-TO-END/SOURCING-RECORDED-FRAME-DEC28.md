# Recorded photo frame in a narrow preview, December 28

Sourcing publishes authored position, target, up, vertical field of view, frame aspect and preserve-camera policy when a selected photo has a recorded camera. The captured PNG test now checks the authored lens and its persisted edit. This does not currently prove that a narrow viewport fits the full photo frame.

The React camera parser consumes the pose, authored field of view and frame policy, but drops the frame aspect. The Three rig uses the active perspective camera for projection and picking. The native WGPU scene bridge likewise drops frame aspect from the camera record. It stages the orbit against the snapshot, while picking and rendering also consult the live projection spec.

Both shared scene kits already expose and test the same framing function. For a viewport narrower than the recorded frame, the effective vertical field of view must widen enough to retain the authored horizontal field. A wider viewport keeps the authored field. The recorded field stays in the camera model and history. The effective field belongs to the applied projection used by drawing and pointer rays. Ordinary cameras without frame metadata must retain their current behavior. A change to this wiring needs explicit narrow/wide and detach/rebind cases from the existing neutral scene-media corpus.

At 09:55 UTC this is a confirmed source gap. React integration and native projection custody are under parallel review. The channel 28 descriptor run is funded and has advanced through browser support, native source admission and its first Cargo workspace refresh. Production frame parity still awaits implementation and native or browser execution.

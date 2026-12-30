# Stable animation clips in the glTF viewport

The editor now allocates persistent clip identities in the per-document view configuration when animation mutations insert, delete, move or permute clips. It publishes these identities beside the artifact edits through the existing configuration-following hook. Open and source replacement clear that document's previous clip lineage. The rig assigns identities by the original animation index even when some animations have no playable preview, and the scene cache includes the animation lineage.

Playback now uses those identities to keep the active clip and playhead when the clip moves, is renamed, or shares all its keyframes with another clip. Deleting the selected clip returns to rest. The packed smoke script now removes an earlier animation while the later clip is scrubbed, verifies the playhead and exported track list, and then deletes the active clip.

All three authoritative-ID transport regressions failed before the change. The focused transport suite passed 16 tests, and the mounted rig and timeline suite passed 28. The production pose samples agree with Three.js AnimationMixer. The compiled Rust leaf harness and independent Python oracle passed six animation edits and four camera states. The native integration fixture and six changed implementation files parse. The packed smoke script parses. Full native and packed browser execution remain pending.

## Shared preview import

A missing shared B-rep attachment module blocked adjacent renderer suites. The scene decoder now imports the existing 262,144-byte limit directly from the topology owner. Both readers accepted the exact limit and rejected the next byte using the same cube fixture. The topology admission suite passed. The wider rerun passed the 22 transport and pose tests, then three stage suites failed at import because the drawing module expects an absent analytic section export. Repair of the drawing boundary is in progress.

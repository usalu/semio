# Concurrent glTF viewport rig decoding

The renderer previously kept a single process-wide parsed rig. Alternating two unchanged scenes displaced that cache entry on each access. The old runtime decoded two 2,048-node fixtures 16 times across eight alternating rounds. The inputs were 62,389 and 64,437 bytes.

Each viewport now holds one parsed reading for its current rig. The scene's animated-instance marking, material preview and playback stage share that reading. The parser prepares the animated-node and skin membership sets and indexes material variants by their authored identity. Instance updates reuse those sets. Closing a viewport retires its reading with its React owner, and changing one viewport's rig leaves the other viewport's reading in place.

The mounted regression decoded each unchanged fixture once, then decoded only the updated rig after editing one viewport. Reopening a closed viewport decoded its input again. It also checked per-viewport material selection, animated instance marking and unchanged reading identity. An independent Lodash reference reproduced the counts. The final mounted suite passed 18 cases and the adjacent rig and locale suite passed 55. The renderer TypeScript syntax check passed.

The adjacent rest-pose tests exposed divergent fallback text. The fallback now uses its shared localized labels, returns no notice for a missing rig, and retains the localized explanation for malformed input. The six cases cover absent, empty, valid and malformed data in the available locale paths.

The packed browser run and release performance measurements remain pending.

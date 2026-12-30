# Retained 3D publication ownership investigation

No 3D Duplicate mutation producer was implemented in this tranche. The mounted command still refuses Duplicate.

The 3D CreateWidget leaf owns a Widget and a final insertion index. MoveWidget and ConnectSynapse own names and payloads; the Generation3dMutation aggregate implements RetireOwned. The selected sequence transfers a Vec<Widget> but the current GraphEditor constructs a synchronous host copy and cannot satisfy bounded work.

The reference selects widgets in document order, chooses each free ID against all prior widgets and copies (stripping a trailing numeric suffix before trying _2 onward), offsets stored placements by 24, and traverses original wires in order, copying only wires whose two endpoints were selected. It assigns free sN wire IDs. A complete producer must charge traversal and string work, retain displaced original IDs during rename, keep all leaves until one revision-validated publication, and use controlled retirement on every incomplete path. CreateWidget is an upsert, so a stale root or unverified free ID can overwrite an original rather than merely fail.

The mounted Duplicate+Undo law remains ignored and no Rust compile or native test was run. The repo tools exec Node inspection request waited over 114 seconds for a 1 GiB capacity reservation and was cancelled; direct read-only file APIs were used.

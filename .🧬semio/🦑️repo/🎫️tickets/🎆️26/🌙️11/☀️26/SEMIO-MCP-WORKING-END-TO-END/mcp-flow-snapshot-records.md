# Large MCP Snapshot Records

The flow runner cut each serialized JSON line at 40,000 characters. The gateway could successfully create and snapshot a real folder artifact while the recorded fixture was invalid JSON. A model flow that parsed its recorded content could then report failure even though the gateway returned both document images.

The regression creates `large-probe` of kind `os.agent.probe/v1` with an initial object whose `value` is 32,768 repetitions of `é`, then calls `artifact_snapshot` for the same ID. Both calls must succeed and the snapshot must contain both images. On the old runner, jq failed to parse the snapshot line. After removing the cut, jq read both images and Node independently decoded the 65,957-byte SPR and found the original UTF-8 value. The checked gateway was the ticket's native coverage binary on a fresh isolated folder.

The red and green JSON Lines output remains in the ticket's generated directory. The green snapshot contains 87,944 base64 characters for the SPR and 8 for the pack.

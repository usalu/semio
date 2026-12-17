# Native MCP Reply Peer Drop

The native stdio worker wrote ordinary replies through the raw sink. If that reply hit a broken pipe, the session stayed open and other accepted tool handlers kept running. Stdio replies and root negotiation now use the same session emission boundary as progress. It closes the session and cancels all accepted contexts when the output sink fails. The raw writer stays owned by the session.

The neutral `reply-peer-drop.json` fixture starts a tool request and waits for progress before breaking the writer on a separate ping reply. The writer deliberately accepts later frames so the Python client can verify the active tool's cancellation response. Repo run `20261217T052821711Z-9343-op711l` reproduced the old behavior when the active tool finished normally after the broken reply. Repo run `20261217T052843353Z-9619-zf1ray` passed under a 384 MB reservation. The active tool returned its original request ID with cancellation code `-32800`. The current native MCP link, ordinary remote-cache structured response and Ajv wire regression also passed.

The test breaks one reply write in the real stdio serve loop. It does not publish an installed generation or change the reader's end-of-input handling.

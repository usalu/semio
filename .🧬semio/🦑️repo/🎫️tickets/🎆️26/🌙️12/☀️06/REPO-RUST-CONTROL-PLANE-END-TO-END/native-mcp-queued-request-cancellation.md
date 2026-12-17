# Native MCP Queued Request Cancellation

The stdio reader processed cancellation notifications before queued tool requests had a session context. Unmatched cancellation IDs occupied the bounded pre-cancellation table. When that table was full, a later cancellation for an actual queued request could be discarded and its handler could start.

The stdio queue now registers a context for each accepted request before the reader proceeds to the next frame. The worker routes the request through the registered context and finishes it through the existing session path. Duplicate IDs use the same session checks and return the reserved queue slot when rejected. The queue stays bounded by the existing handler limit.

The neutral `queued-request-cancellation.json` fixture reserves one worker and one pre-cancellation slot. The Python stdio client holds the worker, fills the pre-cancellation slot with an unmatched ID, queues and cancels a real request, and waits for a synchronous tasks/list response before releasing the worker. It independently checks that the first call succeeds and that the queued call reports `-32800` without executing its handler.

The 384 MB Repo proof `20261217T045343351Z-83502-bxwela` failed with the old source because the queued tool started. The same proof passed with current source in `20261217T045412469Z-83855-rt8oxk`. That run also linked the native MCP library and wire server against authenticated retained dependencies and passed the remote-cache stdio and Ajv regression. It did not publish an installed generation.

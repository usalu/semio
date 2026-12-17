# Dashboard task terminal resize delivery

A terminal pane fitted its local screen and recorded the dimensions as sent before asking the connection to queue the resize. The outbound queue can reject a message under backpressure. Once it drained the dashboard could wake and repaint without retrying, leaving the task's PTY at the earlier dimensions.

The dashboard now records dimensions after a successful enqueue. Connection drain already wakes the dashboard, so the existing frame can send the latest visible size. A later geometry change replaces an unsent size without building a retry queue. Successful sends remain deduplicated and the local screen still fits on the first frame.

The neutral fixture covers a successful initial size, a failed enqueue followed by the same-size retry, deduplication after success, and a geometry change that supersedes a failed size. The source-order check reproduced the one lost retry and verified the corrected commit order. An independent SQLite statement reproduced all six delivery expectations. The mounted headless test remains unrun. No compiler or dashboard process was started.

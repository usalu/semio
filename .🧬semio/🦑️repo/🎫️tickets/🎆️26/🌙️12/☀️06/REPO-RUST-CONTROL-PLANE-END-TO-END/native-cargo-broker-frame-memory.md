# Native Cargo Broker Frame Memory

The native broker previously read child protocol lines into unbounded strings and placed them in an unbounded channel. The broker now reads line-delimited UTF-8 frames with an authored 64 KiB limit and lets the pipe apply backpressure after 16 pending frames per connection. It stops reading on missing delimiters, overlong frames or invalid UTF-8. Valid messages retain their existing wire shape and admission semantics.

The Rust tests mount the actual frame reader and shared boundary fixture. Python's bounded stream and UTF-8 implementation and SQLite independently matched all seven verdicts. The edited Rust sources parsed with the pinned formatter, and scoped source whitespace and path checks passed. The mounted native tests and live binary qualification remain unrun. The native Cargo output classifier also now borrows its static schema tags instead of allocating them on each line. Native type and runtime proof are pending.

The limits apply per compiler connection. The queue retains at most 16 messages, and the reader and consumer can each hold one more frame. Authenticated growth continuation across Cargo attempts remains open.

The native driver also now gives success precedence when a child already finished, returns cancellation as 130 before starting or repeating a failed attempt, and caps each backoff sleep to its remaining time. Previously a cancellation observed just after a failed attempt returned that attempt's compiler status. The mounted retry-round test uses six neutral status vectors. SQLite matched them and the final Rust source parsed. This establishes the source decision and an independent oracle. The source-bound native test still requires an admitted build.

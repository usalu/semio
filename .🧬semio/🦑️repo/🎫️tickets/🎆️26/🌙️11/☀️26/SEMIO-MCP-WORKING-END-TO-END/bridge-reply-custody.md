# Bridge Reply Custody

The bridge retained one latest application reply and one latest shell result per connection. Concurrent requests could overwrite an unread reply and then time out.

Each connection now has separate, bounded reservations for application frames and shell command results. Callers reserve before dispatch; replies must match the correlation, and application replies also match the instance. The first matching reply is retained. Dropping or consuming a waiter removes its reservation. Both categories allow at most 64 outstanding requests per connection; application replies are capped at 256 frames and 1 MiB, and shell faults at 1 MiB. Unsolicited, duplicate, mismatched and over-budget replies are discarded.

Language-neutral fixtures cover reverse order, mismatched instance, unsolicited and duplicate messages. The independent TypeScript oracles pass in isolated Vitest; repo test-file timed out after 300 seconds. Rust quick tests also cover disconnect, reservation exhaustion, oversized responses and release after drop or consumption. Rust compilation and execution are delegated to the coordinating agent.

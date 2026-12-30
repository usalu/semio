# Cooperative graph-generation handover law

Status: proposed protocol contract, not implemented. It does not authorize interrupting the active predecessor or publishing a graph from incomplete observations.

A successor requests a cooperative pause using its authenticated generation identity, a unique request ID, a deadline, and a monotonically increasing fairness position. The predecessor keeps servicing attached clients and cancellation until it reaches an eligible durable checkpoint. Later requests cannot indefinitely displace an earlier live request. Expiration or cancellation gives an explicit retryable outcome; it never authorizes forced termination or acceptance of unverified data.

A checkpoint offer requires all claimed finished facts to be durably flushed, the exact source observation and producer generation to be recorded, and unfinished work to remain marked unfinished. A failed flush or incomplete checkpoint leaves ownership and existing clients with the predecessor; the requester receives a retryable failure and may retry with bounded backoff. At a successful checkpoint the predecessor must either retain and later resume every attached invocation unchanged, or transfer it under an explicit authenticated retry contract. Cancellation remains effective across the transition.

The successor authenticates the checkpoint, generation, and schema and applies canonical fingerprint checks for its own source scope. Changed, absent, incompatible, or unauthenticated facts must be recomputed or fail under the existing rules. Publication requires every requested owner and dependency to be present, valid, and from an admissible source. A source change during validation invalidates affected facts and restarts the bounded validation attempt. A failed transfer cannot create two publishers for one ownership epoch.

Fairness is conditional. After a live request is admitted, if an eligible durable boundary can be reached within budget, required resources are eventually granted, clients do not cancel, and observations eventually stop changing, the predecessor must yield within a bounded number of successful checkpoint opportunities and the requester must obtain ownership or receive an explicit retryable failure by its deadline. Continuous drift, unavailable resources, or an inability to checkpoint cannot guarantee completion; they remain visible as progress or bounded failure and cannot become a valid cut. Scheduling bounds and backoff require implementation-specific configuration and measurements.

## Language-neutral transition cases

| Case | Input event sequence | Required observable outcome |
| --- | --- | --- |
| Busy clients | Pause requested, clients attached, complete checkpoint | Fair checkpoint yield; every invocation retained or explicitly retried. |
| Partial flush | A finished owner fails to flush | No ownership transfer or publication; clients remain serviced; retryable failure. |
| Repeated arrivals | Older request remains live as newer requests arrive | New arrivals cannot repeatedly jump the older request at eligible boundaries. |
| Unending drift | Each revalidation finds changed observations until deadline | No stale graph publication; visible progress and bounded retryable outcome. |
| Drift then quiescence | One fact changes during transfer, then inputs stabilize | Revalidate or recompute affected facts before completing; reuse unchanged facts only after canonical checks. |
| Changed required dependency | A requested dependency becomes missing during revalidation | Ordinary missing-dependency failure; never drop it to complete handover. |
| Incompatible generation | Schema or producer identity cannot be authenticated | Reject reuse; preserve client contract and retry or recompute. |
| Requester cancellation | Requester cancels before transfer | Remove request promptly; predecessor clients and ownership remain intact. |
| Cancellation during transfer | Attached invocation cancels after checkpoint offer | Cancellation remains effective exactly once across ownership epochs. |
| Predecessor failure | Producer fails before durable completion | No partial checkpoint publication; explicit retryable or normal owner failure. |
| Competing claim | Two successors claim the same checkpoint | At most one authenticated epoch publishes; loser retries or fails explicitly. |
| Healthy completion | Authenticated complete checkpoint, stable input, resources granted | Validate all required facts; obtain ownership and publish only the complete graph. |

These cases define expected behavior for a future neutral corpus and independent oracle. The present same-read owner recycle proves neither cross-generation client transfer nor this fairness guarantee. See native-graph-handover.md for observed current behavior.

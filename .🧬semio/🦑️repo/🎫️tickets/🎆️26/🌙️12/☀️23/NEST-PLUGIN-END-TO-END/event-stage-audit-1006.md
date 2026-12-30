# Event stage observation 10:06 UTC

Read-only local `.🧬semio/🦑️repo/🚧️blockers/g1-server.jsonl.stage`: priorSize 1,419,249, batchSize 530, log size 1,425,837, later bytes 6,058. SHA-256 of exact prefix and staged batch both match the marker; suffix ends in newline. This point-in-time comparison does not prove event replay validity, writer quiescence or remote replica custody.

All four implementations reject log size beyond prior+batch before recovery: `📡️events/🗄️store/🦀️.rs`, `📡️events/📦️packages/🐹️go/🗄️store/🐹️.go`, `💻️client/⌨️cli/internal/eventstore/🐹️.go`, and `🚧️blockers/🗄️store/🟦️.ts`. TypeScript ownership documents the same kernel sidecar lock as Rust. A safe superseded-marker recovery must acquire the common owner, re-read and validate exact prefix and batch, validate all later event records through normal replay, and account for remote writer/replica ownership; do not truncate the suffix. This audit did not establish cross-host exclusion or remove any marker.

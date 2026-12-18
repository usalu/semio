# Playground factory owner collision

The WFC stock model log records failure on captured source `sha256:5f17b17a7455c93a557014a988ebd6c15c15ac63afe6cb8bfd686bd4daef4821`: playground inference reported `Duplicate component identity: stdio-pdf`. The current PDF owner manifest explicitly declares three shard manifests; all four are real plugin-kind Cargo components sharing `semio:stdio-pdf`. The original two playground scans treated each as an independent plugin owner.

Both collectors now group candidates through `🎮️playground-targets/🧩️factory-owners.mjs`. It reuses the factory roster parser, keeps the unique authored roster owner and its playground rows, and requires every exact roster path and Cargo package, matching plugin identity, component kind, role, catalog publication and cdylib target. A shard cannot supply playground rows, and an unrelated duplicate, missing slot or impostor is refused. The owner is independent of enumeration order.

Managed Bun ran `🧪️factory-owners.test.ts`: three tests and 26 assertions passed. The neutral corpus is checked against SQLite; the final test runs both actual collectors over the current real PDF owner and all three shard manifests and compares their output. This does not execute WFC planning or prove a new publication; no native build was run.

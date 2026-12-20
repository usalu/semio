# Repo-MCP Retry

The fleet mesh service log reported `stage repo-mcp starts with 1 job(s)` at 2026-12-20 16:27:54 UTC, after the earlier replica-catching-up refusal. Its outcome was not yet observed. The same log reported disk pressure with 28.45 GiB free against a 41 GiB floor at 16:26:14 and started another service-owned collection request `e1456a805901`.

The independent dry-run request `11aea1380e95` remained `requested` after its client stopped waiting at 600 seconds. The client timed out, not the request; do not submit a replacement solely for that reason. The targeted Cargo check remained active, retrying compiler units after a temporary memory-admission refusal.

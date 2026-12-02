# 📬 Worker Feedback Wave 9 (12/02 02:50)

Source: a worker report the user forwarded (full report `📈️progress-2026-12-02-night.md`, which has not replicated to g1-server yet). Each proposal is mapped to live work or a new lane.

| Proposal | Status | Lane |
|---|---|---|
| Hermetic tests (no real warden/paths/grants; comparable to baseline) | new lane | H446 (builds on H413, H417b, H421b) |
| Measured resource predictions (medians per kind, not multiplied worst-case quantiles) | new lane | H447 (a) |
| Grow or wait, never refuse (grow, wait, run alone before refusing) | new lane | H447 (b), stacks on H384 |
| Narrow file-event subscriptions (one per daemon, no recursive repo root, no history replay) + lint | extended into existing lane | H440 (also fixes fseventsd growth) |
| Typed, bounded progress on every wait and loop, with deadline | staged earlier (H342/H347), restaged and extended + lint | H445 |
| Fleet graph service (one machine seals the graph per revision; laptops fetch) | largely live: H337 exchange and slice fetch, H418/H420/H422 producer and publish, H433 bounded read; verify in the next census | (census) |
| Registry checks at edit time (crate rename updates 📋️build-owners.json in the same change) | new lane | H448 (a) |
| Checked-in end-to-end target `os-mcp:e2e` | new lane | H448 (b) |

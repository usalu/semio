# Fleet roster, 2026-12-23 21:40

At 21:39 agents began to stop with "usage limit" (HTTP 429). The weekly window showed 77 % and resets at 22:00. Stopped agents keep their work: resume them with SendMessage, do not start new ones.

| Agent | Id | State at 22:04 |
|---|---|---|
| model | a8f9e602d13c976d1 | stopped by the limit, resumed 22:04 |
| inputs | adcc5d8a15245865c | stopped by the limit, resumed 22:04 |
| answering | ad473c79bcadbb7cb | stopped by the limit, resumed 22:04 |
| authoring | a28e13ee977673c79 | stopped by the limit, resumed 22:04 |
| responses | a35f787aad856f63c | stopped by the limit, resumed 22:04 |
| baseline | ac7d34777b7690970 | stopped by the limit, resumed 22:04 |
| codecs-physical | a2a59127572cb3689 | stopped by the limit, resumed 22:04 |
| codecs-text | a81f72bbd9c52df1e | stopped by the limit, resumed 22:04 |
| test-registration | a0ff85dfcc211c312 | stopped by the limit, resumed 22:04 |
| viewer | a8acead29025498a0 | stopped by the limit, resumed 22:04 |
| signature | a5a031161a66e1726 | stopped by the limit, resumed 22:04 |
| conditions | a1db87e2bcbd2984b | stopped by the limit, resumed 22:04 |
| block-list | a1bee93183d7f4b92 | stopped by the limit, resumed 22:04 |
| exchange | a5009588b135372e5 | stopped by the limit, resumed 22:04 |
| templates | a262cda6ad9c462e9 | written, waits for the Rust round |
| audit multi-user | ab912222d22288ac1 | finished, findings are in the plan |
| audit accessibility | a163dde6ca61d2b50 | finished, findings are in the plan |
| a11y | a13819cff9da88cbe | started 22:09 |
| audit serve | a1f86948e2ec9c4c4 | finished, see live-run-path.md |
| session forms-extensions | local_bad4eb37-355f-47f2-ba4a-28d929702f2c | written, Rust not compiled; its helper server was ended to free memory |
| session forms-scale | local_faf101ee-31a0-421f-8725-41ac2b73152d | written, Rust not compiled; its semio helper server was ended to free memory |
| session forms-journeys | local_fb3eef71-1313-4c38-9c20-a4ff22e4c1ae | stopped by the limit, resumed 22:04 |

Rust loop: `rust-loop.sh local`, started 21:37. Round 1 failed on a stale lock at 22:03; round 2 started 22:03.

Memory: every child session starts a semio helper server that reserves 724 MB of build memory for as long as the session is open. Three sessions held back 2.2 GB and Rust could not start. Start no more child sessions; use subagents, which share the coordinator's server.

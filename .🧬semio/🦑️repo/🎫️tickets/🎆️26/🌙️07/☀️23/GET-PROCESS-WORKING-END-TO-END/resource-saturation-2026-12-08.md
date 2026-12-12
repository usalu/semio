# 📊 Resource Saturation Check (2026-12-08 16:36)

## Machine

| Resource | Capacity | In use | Note |
|---|---|---|---|
| CPU | 10 cores | load 6.5 (5.6–6.6 over 15 min) | about 65 %; the bursts come from cargo and the Rust compiler |
| Memory | 16 GiB | about 30 % pressure (70 % free) | the cap is one 7 GB cargo build at a time; two would swap and crash the Rust compiler (seen earlier) |
| Disk (Data) | 228 GiB | 163 GiB used, 40 GiB free | old cargo units (older than 12 h) are pruned when space runs low |

## Agents

Five agents are working, plus a background script. They are split by task size:
- Sonnet does the complex tasks.
- Haiku does the read-only audits.

| Agent | Model | Work |
|---|---|---|
| Receiving scope | Sonnet | binding invariant, the window-restore work limit, owner conversion, suites |
| Snapshot-lane capabilities | Sonnet | the issuer root fix, then the `os-hub:dev` Hub server |
| Dispatch overhead | Sonnet | a fast path for ephemeral commands (17 ms per command) |
| Extension exhaustiveness (new) | Sonnet | missing steps, previews and constraints in metal, wood, concrete and robotic |
| Feature coverage audit (new) | Haiku | feature list versus browser scenario and native test coverage |
| Editor per-target suite | script | started by the preview agent, which has finished |

## Why it is not 100 %

- **Memory:** compiling is limited by memory, not by CPU. A Process3D test build needs about 7 GB. Running two at once on 16 GiB crashed the Rust compiler before. So `repo capacity` lets cargo builds through one at a time, and the other agents meanwhile work on edits, audits and tests that need no compiling.
- **Serial dependencies:** two steps have to wait on others:
  - Two-human Hub journeys wait on the snapshot-lane fix.
  - The `machines-all` Chrome re-run waits on the receiving-scope fix.

  Their slots are filled with independent work: the two new agents.

## Next

When a cargo slot frees up, the next queued build runs automatically. When a blocking fix lands, the dependent step starts at once: the Hub journeys, then the dev rebuild and the Chrome re-run.

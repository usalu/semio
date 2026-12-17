# Captured Process Source Freshness

Compared the active cut `b4a48ffd48e2` to the live worktree using streamed SHA-256 per regular file and path-set comparison on 2026-12-12. The cut manifest names digest `b4a48ffd48e287b151ca9fcbfe6467298ab7e4cc295aacdbbb92457ca53d3ccc`. No content or path differences were observed in the inspected scopes:

| Scope | Files on each side |
| --- | ---: |
| Process plugin, including authored tests and JSON fixtures | 662 |
| Hub Process composition | 21 |
| Shared framework 3D modules | 797 |
| World3D snapshot, scene and modelling | 12 |
| OS renderer modules | 3319 |

The scan omitted AGENTS.md, dependency lockfiles, generated folders, node_modules, target, binary assets and logs. It compared file contents rather than modification times, and did not follow symlink entries. This is a bounded freshness check, not a proof of the complete transitive build inputs, generated outputs, live server assets or reproducibility. Ticket-local browser scenarios/configs were deliberately excluded.

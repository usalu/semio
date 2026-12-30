# Tool-run main test closure split

The previous 926-line general suite already resides in the companion (`🧰️framework/🔨️modules/⏯️tool-run/🧪️tests/🥣️companion/🦀️.rs:38–39`); main no longer links it. The main root links the following test modules:

| Module | Physical lines | Approximate nonblank, non-comment lines | Move consideration |
| --- | ---: | ---: | --- |
| `🗄️trace-store/🎟️funded/🧪️tests/🦀️.rs` | 196 | 182 | 265,852-row release test writes private `store.data.replace` at line 16. |
| `📨️payload/🌊️stream/🧪️tests/🦀️.rs` | 65 | 61 | Zero-copy law accesses private `pages` pointer at line 21. |
| `🤝️shared-work/🦀️.rs:97–142` inline tests | 46 | about 35 | Public subscription behavior, import `semio_framework_tool_run::shared_work::*` and `ToolRunId`, `ToolRunIdentity`. |
| `🪪️group/🦀️.rs` | 8 | 6 | Public `ToolRunId` operations. |
| `🧪️tests/⏱️effect/🦀️.rs` | 63 | 55 | Included as helper by both funded and payload suites; moving both moves this helper closure too. |

These are physical/nonblank approximations, not the authoritative compiler-admission active-line counter. The reported host closure is 4280/4000, and no existing single >281-line public-only test module was found. Moving all of the above could exceed the required reduction but the two explicitly identified private accesses need a deliberate minimal testkit seam or an equivalent public testing strategy. Substituting `apply_ops` for direct trace seeding changes retained log/accounting; dropping the payload pointer assertion loses zero-copy proof. Do not silently weaken either law. Existing `🕹️actions` and presentation crates already depend on main, so moving a main production module into either creates a dependency cycle. An independent lower-level owner for a cohesive production module is a larger architectural option. No build or source edit was performed.

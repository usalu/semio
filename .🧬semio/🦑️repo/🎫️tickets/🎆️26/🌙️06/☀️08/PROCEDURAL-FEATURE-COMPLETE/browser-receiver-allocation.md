# Browser receiver allocation

React and Wgpu keep their existing independent module-level receiver sequences starting at 1. Both now validate each allocation as an integer in 1..=u32::MAX before issuing it, and reject after exhaustion rather than wrapping or duplicating. Wgpu preserves Promise rejection from createApp on exhaustion. The language-neutral fixture covers the last two values and permanent exhaustion, and a SQLite sequence independently checks fixture results.

The earlier Vitest-compatible fixture run passed two tests before the SQLite comparison was added (20261228T060137824Z-69561-dvm4th). The updated SQLite fixture and touched-file typecheck were submitted together through repo but did not return after more than two minutes; the waiting tool call was terminated. No result is claimed for those checks.

These counters are module-scoped, not cross-realm activation identities. The actor activation generation is still absent from document effects and terminal tokens, and the guest operation allocator may reset on guest recreation or wrap; see activation-nonreuse-audit.md. A fresh receiver prevents ordinary same-module createApp and recovery reuse, but does not establish cross-realm or cross-process queue retirement.

# Sourcing Command Stall Causality Audit

The coordinator reports old serving Wasm (receive-command client source 519422001c01…) produced plugin.command-stalled after add/count and undo, then minimum set/clear; live ingress source was identified as c246b3b3c3a4…. This audit did not independently verify hashes or rerun that browser.

## Structural boundary

In 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs:57–65,97–103, each turn resumes the lane before exchange. The pageless path checks for an existing entry before lending, preserving a partial empty-lane lend. The focused law at :450–474 alternates page-bearing and pageless small-grant turns and checks eventual acquisition; it does not exercise a decoded Sourcing command or prove the browser scenario.

The stall guard at :152–171 is later: exchange_generic calls plugin_exchange_turn; quiet means unchanged fuel and retained progress and empty frames, effects and events. It emits the fault only when the streak reaches its limit and the command is still Decoded. Thus a repeated fault under this implementation establishes postdecode exchange execution, not just inability to acquire an empty ingress lane. The ingress fix addresses one upstream starvation mechanism; it does not structurally establish that the previously observed postdecode quiet path is repaired. A changed schedule might still alter the observed outcome, so only a refreshed run decides it.

In ⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs:119–135,156–163, constructor pending, ingress pending and manifest progression can return empty output; manifest receiving has several independent Ok(None) stages in ⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs:269–295. The current fault does not identify which stage or grant prevented progress.

## Existing telemetry and minimal probe

The existing exchange trace at plugin-exchange/🦀️.rs:118 identifies only the instance and whether a command is present. The silent typed-operation trace at ⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:333–340 names a continued typed operation and its gates, but is not a general witness for pre-dispatch command receiving. Runtime diagnostics are off by default and bare Wasm requires host activation (🧰️framework/🔨️modules/⏱️trace/📏️ceilings-and-diagnostics/🦀️.rs:94–133); no usable plugin host setter was established in this audit. No rebuild-free stage classification is established.

After the exact refreshed artifact is available, repeat the same-session add/count, undo, minimum set and clear, retaining only UI checkpoints and the command fault code, instance and sequence. A matching plugin.command-stalled is a postdecode witness; a timeout without it is inconclusive, and success verifies only that run. If it repeats, add or use an authenticated bounded witness at the quiet exchange return that reports the exact owner/manifest stage, applicable grant and held Source state; then reproduce the smallest matching case. Do not treat the typed-operation trace or lack of a fault as proof of the ingress cause.

No production files, processes, builds, browser sessions or signed-ready data were changed or inspected by this audit.

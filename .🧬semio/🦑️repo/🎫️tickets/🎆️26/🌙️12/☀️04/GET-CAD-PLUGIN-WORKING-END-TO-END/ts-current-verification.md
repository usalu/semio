# CAD TypeScript verification — 2026-12-08

`repo typecheck` for the CAD plugin and spatial kernel was started through the repository MCP. Its result is pending.

`repo test-file` for layering, semio spatial kernel, and Vitest routing initiated the `@semio-tech/s-spatial-kernel-semio-session-rs:wasm` prerequisite but the MCP call timed out after 300 seconds before a test verdict. This is neither a pass nor a test failure.

Previous results are documented in `ts-reverification.md` and `ts-status.md`; those results do not prove current head. No source was changed in this verification.

## CLI verification

`repo test-file` for CAD artifact and renderer passed: 148 and 79 tests respectively, exit 0; all 92 used files unchanged on live tree, source snapshot `c4a99655e555`.

`repo typecheck --local` selected 243 CAD and spatial-kernel files, ran its compiler, and started a generated-input target requiring graph planning. This remains pending host capacity; no typecheck verdict yet.

Typecheck finished exit 2 without a TS verdict: `@semio-tech/framework-actor-rs:typegen` failed because repository Cargo could not start natively (registered Cargo tool, launcher, registry or working directory refused before capacity; cargo:test exit 2). The run reports 30 of 184874 source inputs and 2 of 3567 tool inputs changed while it ran; result describes snapshot `c4a99655e555`. No CAD TypeScript diagnostics were reported.

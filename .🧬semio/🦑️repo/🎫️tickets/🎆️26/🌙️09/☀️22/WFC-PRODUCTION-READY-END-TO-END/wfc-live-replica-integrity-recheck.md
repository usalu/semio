# Live replica integrity recheck

Read-only checks on 29 December after reports of unrelated glTF and test-include regressions found no regression in these scoped owners:

- The existing Hub workspace inheritance checker resolved 4,896 inherited member dependencies and all eight Norm aliases to their exact declared packages (run 20261229T202433911Z-90600-i2apmb).
- The child-store parent and all three borrow files still match the authenticated recovery SHA-256 values recorded in `wfc-child-borrow-recovery.md` exactly (run 20261229T202447950Z-96775-9yt6bv).
- Existing source checks pass for the canonical jobs owner and mounted gated dequeue (20261229T202434028Z-90601-qupjrn), the kernel/facade/reactor/wire chain (20261229T202434028Z-90599-mg39ke), and ToolRun queue identity transfer plus refusal restoration (20261229T202447887Z-96774-exr3k1).

These checks observe the live shared workspace at their respective run times. They are structural and digest checks, not a held source snapshot, compile, or runtime proof; concurrent replication can change source afterward. No runtime source was edited and no compiler run.

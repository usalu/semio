# Fleet Mesh Help Scope

The shared catalogue now declares `--json` as the sole local option for `fleet mesh`. Previously the help page inherited the parent Fleet options for status, collection and scheduling, although the managed mesh parser rejects those options and the native reach selector accepts only the mesh JSON switch among local options. The published MCP mesh tool already used the same local flag scope. The native and managed command implementations, global options and report formats were untouched.

The exact neutral help case failed before the catalogue change in `20261217T080410635Z-36444-l5v4ad`. The two English and German mesh snapshots and both compact catalogues were updated in `20261217T080442130Z-37056-pity9c`. The native help generator and independently rendered Bun pages agreed with all six mesh, status and readiness snapshots in `20261217T080509079Z-37442-f6djll` under a 256 MB Repo reservation. The reusable `tools-verify-help-proof.py --fleet-mesh` invocation also checks both embedded catalogue projections against the authored catalogue.

The managed operations scoping test and the existing pure mesh argument parser fixture passed with 287 assertions in `20261217T080525760Z-37798-mmsuir`. No peer command, storage operation, full CLI link or installed activation ran. The earlier broad snapshot drift outside the mesh page is separate.

# Native Script Source Audit

The native compiler source root and application Script execution root are separate authorities. The semio backend passes callerSourcePathV1 into semioLocalExecutorV1; that mapper projects original-checkout paths into an issued command snapshot only when the caller repository root differs from its original root. It does not map to the native caller sourceRoot. The native fast path excludes orchestration metadata; its fallback interpolates commands with the original workspace.

The snapshot front door supports admitted source snapshots and retained pins. The authenticated snapshot graph execution projection intentionally projects recognized owner-command script paths from the held source snapshot back to the live checkout. An exact native compiler cut therefore does not on its own establish a frozen application orchestration import graph. The captured-build-command loader authenticates the build tool implementation, not arbitrary application Script graphs. No supported entrypoint was identified that binds the existing compiler cut to application orchestration imports before execution.

Read-only source audit; no operations launched.

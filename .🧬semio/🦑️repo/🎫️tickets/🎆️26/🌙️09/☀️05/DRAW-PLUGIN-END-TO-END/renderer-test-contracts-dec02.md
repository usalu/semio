# Renderer Test Contract Corrections

The strict renderer errors were in test fixtures and declarations. The UtilityTree collection fixture now supplies the required icon, the Table hover mock declares its received action before inspecting it, and ShellSearch uses the supported role-query options.

The natural-save corpus had described removed names, a five-attempt limit and a typed exhaustion error. The current implementation and existing engine tests instead use six attempts and propagate the revision-change error when exhausted or aborted during a failed attempt. The corpus and test now describe that current behavior, using an explicit neutral schema checked by Ajv. The previously unregistered ShellHelpers corpus suite is registered in the renderer Vitest suite table. No production runtime was changed.

All four focused suites passed on the managed local route. A narrow `repo typecheck` requested six generated owners and a graph start, so it was stopped before compiler/generator work. The canonical full renderer package tsconfig passed `tsc --noEmit --incremental false` with exit 0 and no diagnostics, through `repo capacity run` at one CPU / 1500 MB and `repo tools exec --light`.

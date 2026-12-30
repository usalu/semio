# Preflight runtime import check

The current process Warden owner 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts:629 now exports coveredUnadmittedWardenClaimsV1, consumed by its loop at 🔁️loop/🟦️.ts:21,683. The original 45704 failure predates this live repair.

Two import-only checks used `repo tools exec --light bun -- -e` with await import(path) and no function invocation. Run 20261228T081558402Z-16694-1y8ydx loaded Warden loop, repo dev command owner and playground prepared owner. Run 20261228T081621349Z-17797-pme5zm loaded dev/🚦️preflight/admission.ts, dev/🚦️preflight/🚪️gate/🟦️.ts, dev/🌱️birth/🟦️.ts and repo build/🌡️host-capacity/🟦️.ts. All returned successfully, so no additional missing static value export surfaced on those current module graphs. No managed preflight, build or source edit was started.

Repeat the same import-only owner list immediately before a launch for a low-cost drift signal. Do not import root 📜️script.ts as a module: its top-level command routing can run work; also do not confuse help with preflight loading because the root router explicitly keeps help from loading command modules. These checks do not evaluate later dynamic imports, semantic compatibility, exact immutable capture or future concurrent edits, and cannot replace normal admission/preflight.

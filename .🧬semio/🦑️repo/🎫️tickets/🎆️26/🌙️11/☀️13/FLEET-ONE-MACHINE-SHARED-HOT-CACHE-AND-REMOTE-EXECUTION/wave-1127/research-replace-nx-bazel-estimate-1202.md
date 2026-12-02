# 🧮 Estimate: Replacing Nx and Bazel With Our Own Build Engine (12/02 13:30)

Read-only survey of the current state; numbers are counts from the live tree.

## Where we stand
| Piece | Today | Owner |
|---|---|---|
| Project graph / inference (5,151 owners) | our Nx plugin `📚️library/🟨️.mjs` + 🕸️graph (fleet-sealed, slices, plan exchange) | **ours** |
| Content store, remote cache, single-flight, remote execution, scheduler, capacity, units, verdicts, land gates | 🗄️cas, 🌐️remote-cache, 🌐️remote-execution, 🗓️scheduler, 🌡️host-capacity, 🧩️units, 🧾️verdict | **ours** |
| Executors | 4,605 targets use `repo:script` (ours), **925 use `nx:run-commands`** (Nx built-in shell runner), 14 `repo:noop` | mostly ours |
| Task runner (task graph walk, input hashing semantics of `namedInputs`/`^default`, outputs restore, terminal output, `affected` via git base) | **Nx** (default backend) | Nx |
| Project manifest format | 1,796 `project.json` in Nx's schema; `nx.json` (one plugin, namedInputs, cache dir) | Nx format |
| In-house backend `semio` | registered, declares every capability native, but only ~934 source lines / 2 test files | ours, thin |
| Bazel backend | 12,999 lines adapter, 202 test files, `MODULE.bazel`; not the default | removable |
| References to remove | Nx: 163 source + 394 test files; Bazel: 103 source + 191 test files | — |

Conclusion: Nx is reduced to the task runner + manifest format; the heavy machinery is already ours. Bazel is an unused alternate backend.

## Work (phased so the fleet never stops)
1. **Contract** (≈1–2 days, 2–3 stages): schema-first own project manifest (keep the `project.json` shape, own executors `repo:script`/`repo:command`), own definition of input hashing (namedInputs, dependency inputs, outputs) — documented, Python oracle.
2. **Complete the `semio` backend to parity** (≈2–3 weeks, ~25–35 stages, 6–8 Sonnet lanes): task graph from our graph, input hashing, outputs capture/restore via CAS, `run-commands` executor, run/run-many/affected/exec, progress + cancellation (H445 waits), failure isolation, run record, terminal output.
3. **Shadow mode on the fleet** (≈1 week, mostly calendar): every Nx run also computes the semio plan + hashes; 📐️conformance reports differences; fix until zero diffs on real traffic. Separate cache namespaces so the two never corrupt each other.
4. **Flip by command class behind the policy switch** (≈3–5 days): `test-file`/`typecheck` (already own) → `run`/`run-many`/`affected` → default `semio`; Nx stays installed as instant rollback (one policy value) for ~1 week.
5. **Remove** (≈1 week, ~10–15 stages): Bazel adapter + `MODULE.bazel` + 294 Bazel files; Nx plugin/adapter/`nx.json`/packages/`.cache/nx` + 557 Nx-referencing files; the 925 `nx:run-commands` targets rewritten to our executor by hand in one change (CLAUDE.md: no compatibility layer, no leftover migration scripts).

## Total
- **≈ 50–70 staged changes, ≈ 4–6 weeks calendar**, roughly 150–250 agent lane-hours — at today's landing throughput.
- The binding constraint is not writing code but **landing throughput** (25–50 min per land on the coordinator, frequent capacity refusals). Landing the pending throughput fixes first (H384 capacity waits, H406 gates on fleet workers, H441/H454 cache server memory, H445/H447) would roughly halve the calendar time (≈ 3 weeks).
- Usage budget: at 8–10 lanes this needs about 2–3 weekly usage windows.

## How the fleet stays productive
- Nx remains the default until the shadow phase shows zero conformance differences on real fleet traffic.
- Flip per command class with a single policy value; rollback is the same value — no redeploy, no restart.
- Separate cache namespaces during the overlap; fleet single-flight, remote cache and capacity are already backend-neutral (ours), so workers keep their caches and readiness.
- Removal happens only after a week of `semio` as default with Nx as fallback.

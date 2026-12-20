# Retained test physical probe

The two inputs in this ticket are `prepare-retained-physical.py` and `retained-physical.ts`. Preparation authors a tiny dependency-free Cargo package with four requested test functions, a fifth trap for unsolicited execution, and observable markers outside the held checkout. It writes only the fixture's three Cargo source files and refuses existing Cargo files. It does not create a repository checkout or copy Repo policies.

Use an already-paired dedicated fixture origin below an authorized, empty, private short scratch folder. It needs the repository policies and registered tools needed by the supplied checked frontend. Repository owners establish that fixture before this probe. The preparer verifies the paired root markers and leaves its launcher and policy files alone. There is deliberately no substitute paired fixture, receipt, runtime, or host grant. Supply the actual checked `repo` or `repo.exe` binary as an absolute path. Supply the active development checkout as the control checkout that provides the authored common snapshot owner. Do not pass the live checkout as the fixture origin.

After the new frontend is checked and the coordinator authorizes the physical probe, run:

```text
repo tools exec --light python -- <ticket>/prepare-retained-physical.py <scratch> <fixture-origin> retained-probe
repo tools exec --light bun -- <ticket>/retained-physical.ts <checked-repo> <control-checkout> <fixture-origin> <scratch> retained-probe capture
```

The final argument can instead be an exact existing digest already held in the same private snapshot store. Capture mode only selects `Cargo.toml`, `Cargo.lock`, and `src` through the real checkout owner. The probe then independently holds and verifies the generation across both cases. The fixture path checks include UTF-8 bytes and cap all mutated or observed scratch paths at 256 units. It refuses inherited scheduler jobs, grants, handovers, host-total overrides, ambient snapshot requests, and disabled capacity. The native CLI's bounded self-reinstall control is set to refuse a repair handoff during the probe.

Both cases reserve scheduler slots through the public scheduler owner in their own private scheduler directory. Before releasing sentinels, the probe observes the two retained requests attached to the exact same queued job. It checks both terminal JSON verdicts, a single scheduler start, a shared watcher and matching unique test harness PID markers. The independent cancellation case waits until the owner's test reaches its live barrier, cancels the follower's actual scheduler ticket, and verifies that the owner still runs and succeeds. It checks the scheduler cancellation record. The snapshot roster and exact receipt/content are checked across both cases. An added target tree or an unsolicited test marker fails the probe.

The sentinels use the registered Python tool through Repo and only wait on a bounded private barrier. Actual Cargo uses the normal host capacity authority. The harness stops and joins the child commands on timeout or error. Its final JSON is evidence only when all checks pass. No process-level invocation, snapshot capture, new native build, or live installation was launched while developing this harness.

Node 24 syntax validation passed in `20261220T144745924Z-18337-wqmgvf`. The Python fixture AST and owner wiring checks passed in `20261220T144745933Z-18338-t23l6r`. Real checkout creation and both physical cases are pending the checked frontend and the authorized paired fixture.

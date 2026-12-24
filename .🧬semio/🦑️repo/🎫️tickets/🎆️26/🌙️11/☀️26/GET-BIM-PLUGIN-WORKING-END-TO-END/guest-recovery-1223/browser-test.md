# Browser check of the crash recovery on component 1223c (run when the main chat says it is ready)

Trigger: the right click panic is fixed, and the framework's `SEMIO_FAULT_INJECTION` raises faults, not traps. So the page injects one: a test copy of the shard worker throws a `WebAssembly.RuntimeError` in a marked turn. Everything after the throw (report, `trap`, restart) is the product's own path. It does not prove that a real guest panic is detected; `guest-fault/🧪️tests` does that part.

1. `~/.frz/planb-recovery` is prepared (`port.py`, `materialized.py`, `inject-trap.py`; all imported names resolve). Only the component is missing:
   `BIM_COMPONENT=<1223c wasm> bun guest-recovery-1223/module.mjs` (copy of `planb/module.mjs` with the recovery copy as root; shim and bridge come from its sources).
   Then serve on 6322: `repo capacity run --memory=1024 -- repo tools exec --light --cwd="$HOME/.frz/planb-recovery/src" bun -- <T>/planb/serve.mjs "$HOME/.frz/planb-recovery/src" 6322 development`.
   If plan B's shell changed since, run `port.py`, `materialized.py` and `inject-trap.py` again first (`port.py` starts from a fresh clone, so the component step comes after it).
2. Load the page, draw one wall, wait until the sync state is saved. In the page:
   `const post = Worker.prototype.postMessage; Worker.prototype.postMessage = function (m, ...r) { if (window.__crash > 0 && m?.kind === "turn") { window.__crash -= 1; m = { ...m, semioInjectTrap: true }; } return post.call(this, m, ...r); };`
3. `window.__crash = 1`, then orbit in 3D. Expect: one "restarting" notice, no crash panel, the wall is back, layout, view and selection kept, further input works.
4. Within 30 s again: `window.__crash = 1`, orbit. Expect: no restart, "Try again" and "Save a copy"; both work; no crash panel.
5. Reload, set `__crash = 1` before adding a spawned program or switching the example (a creation). Expect: the crash panel only.
6. A lost worker cannot be raised from the page; only `worker-loss.test.ts` covers it.
7. German UI: repeat step 3 and read the notice.
8. Crash while a wall is drawn with a typed length: commit one wall and wait until it is saved. Start a second wall (wall tool, click the start point) and type part of a length, e.g. `4`. Set `window.__crash = 1` and type the next character. Expect: the notice, a new instance, the first wall there; no half wall and no second wall; the typed length and the gesture may be gone, and the wall tool can be started again and finishes a wall with a typed length.
9. Crash after an edit, before the journal has written it: commit one wall and wait until saved. Hold the journal: `chmod -R a-w ~/.frz/planb-recovery/data/os` (writes go through the server into that folder). Draw a second wall; the sync state must show it as not saved, otherwise the step proves nothing. Set `window.__crash = 1`, move the pointer in the plan. Restore with `chmod -R u+w ~/.frz/planb-recovery/data/os`. Expect: both walls after the restart, the second one exactly once, then saved; reload the page and both are still there. A missing or doubled second wall is a failure of the replay, which no test has proven in a real host.
   Without holding the journal, also try it quickly once: Enter, then `__crash = 1` and a pointer move at once.

# Supervised Hub Continuation

Run from the repository root with `T` set to this ticket directory:

```sh
repo tools exec --light python -- "$T/hub-continuation.py" --run
```

For a different already-launched owner, supply an unused attempt name, its owner log, PID marker, exit marker and exact `ps -o lstart=` birth string:

```sh
repo tools exec --light python -- "$T/hub-continuation.py" --run retained-attempt "$OWNER_LOG" "$PID_MARKER" "$EXIT_MARKER" "$OWNER_BIRTH"
```

The three paths must be inside this ticket's generated directory. The old invocation retains its recorded owner defaults. A shared `hub-continuation-lock` excludes simultaneous new continuations; each attempt also uses its own fresh directory, so an existing attempt refuses a retry. A hard-killed continuation can leave a stale lock and must be inspected before removal. An older continuation that was already running before this lock was introduced cannot participate in it and must be checked separately.

It waits up to two hours for the existing owner log's ready marker, checks the recorded PID marker, absence of the exit marker, owner birth and original log inode and prefix continuously, and requires the single loopback listener to descend from that owner. Its executable must be an absolute existing executable named `os-hub`; the listener PID, birth, executable path and file identity remain bound through the run. The verified executable is passed to the fixture-user helper, including for a retained source-cut owner. The original owner log remains read-only. The baseline log prefix is captured when the continuation starts; this does not establish its earlier history. Once ready, the catalog verifier must pass and its sanitized receipt is saved as `catalog.json`; the helper receives the privately resolved data root and the bounded prestarted English/German wrapper is run. Process groups are stopped on failed custody, deadline or interruption. The two verdict artifacts must each contain all required collaboration steps and report the verified generation. Only sanitized stage and refusal JSON is printed.

The attempt directory holds wrapper logs, journey verdicts, screenshots, relay data, Vite cache and temporary files. They can contain sensitive browser evidence and must not be printed. The existing Hub data is intentionally modified by user provisioning and the journey. Repo infrastructure and third-party runtime processes may write their own shared metadata outside this directory; this has not been audited or proven isolated. No live run or network request was performed while preparing this continuation.

Fixture-only validation:

```sh
PYTHONDONTWRITEBYTECODE=1 repo tools exec --light python -- "$T/hub-continuation-test.py"
```

It checks configuration and path refusal, a mocked single-listener identity and ancestry, append-only prefix custody, six language-independent verdict cases, and simulated cancellation after owner loss without launching a process. It does not validate operating-system process or executable inspection, the existing owner, wrapper cleanup, or a real browser run. The catalog verifier's separate fixture and limitations are in `hub-acceptance-verifier.md`.

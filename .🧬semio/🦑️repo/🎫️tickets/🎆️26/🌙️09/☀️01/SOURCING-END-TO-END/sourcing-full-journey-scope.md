# Sourcing Full Journey Scope

The default `run-all-journeys.sh` invocation clears inherited `STEPS` before running journey, editing, history, surfaces, collaboration and operations. Explicit journey arguments preserve `STEPS` for targeted runs. This also protects the already-running managed watcher, which invokes the shell entrypoint without arguments.

`journey-full-scope-test.py` uses a stub repository command to observe each journey invocation without starting a browser. The default-suite assertion failed before the change and both default and targeted assertions pass after it. The system Python has no pytest installed, so a third-party test-runner comparison was unavailable.

Verdicts are arrays of `{ step, pass, evidence }`; the validator checks passing rows and both locales but does not encode the complete expected set. Steps are generated dynamically by journey code, so verdict completeness cannot be inferred independently without introducing a shared coverage contract. Clearing the filter at the entrypoint prevents this particular partial-run cause; it does not prove completeness of arbitrary existing verdict files. No full browser run was started.

# Journey step evidence

An individual browser handler could return normally without adding an evidence verdict. A different handler in the same multi-step journey could produce the only passing result, leaving the omitted step invisible in the process exit and reconciliation.

The shared ticket browser driver now records the verdict count before each handler. When a handler finishes successfully, it must have appended at least one verdict. If none appeared, the existing caught-error path publishes a failing verdict for that exact step. A handler can still produce several verdicts. The browser deadline, signal handling, closure, atomic evidence checkpoint and report format are unchanged.

The four neutral JSON cases run against the actual TypeScript driver with simulated browser startup and in-memory evidence output. They cover two passing handlers, evidence missing from either handler, and an explicitly failed verdict. Independent Python produced the same expected reports and exit status. Thirty targeted Node tests passed across the runner, plan, acceptance evidence and watcher. Rel16 was still building. No browser process was started for this test.

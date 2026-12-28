# React hook runtime verification

Direct `repo` script runners mounted the actual production hooks with React Testing Library and JSDOM. The real dependency admission and operation-set implementations were used; unrelated renderer integrations, module preparation, and selected supporting functions were mocked.

- Reload and uninstall: prerequisite reservation while retirement admission was pending, refusal when a prerequisite operation was in flight, automatic suppression, and pre-aborted cancellation passed.
- Installation: recursive prerequisite publication, recursive and independently concurrent wait-cycle refusal with operation cleanup, automatic suppression and explicit restoration, and cancellation of an independent waiter while its prerequisite owner completed passed. Expected errors for refused cases were logged.
- Both runners exited 0. They are in the ticket generated folder as `react-hook-runtime-check.ts` and `react-install-runtime-check.ts`. These targeted checks do not replace the full callback suite or cover real module loading.
- A separate `repo tools exec node` attempt remained queued for host capacity and was cancelled.

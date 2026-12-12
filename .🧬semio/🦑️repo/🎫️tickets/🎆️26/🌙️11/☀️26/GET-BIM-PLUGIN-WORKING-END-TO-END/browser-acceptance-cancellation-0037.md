# Browser acceptance child cancellation

The runner had a cancellation window between successful child exit and the end-of-phase abort check: a later oracle subprocess could start despite the main controller already being aborted. All child launches now use the same acceptance signal and refuse before creating a log or starting a child when already aborted. Existing signal forwarding and phase checks are unchanged.

Red focused run `20261211T003658161Z-82925-6iupex` failed for the missing new owned-run export. Combined acceptance and handoff suite `20261211T003710690Z-83178-hu5xr6` passed 26 tests, including no child/log after cancellation. Existing suite includes fixture-driven SQLite comparisons. No browser, publisher, or native build was started; this does not establish real browser acceptance or real signal delivery across operating systems. Existing exact handoff, source verification, ordinary grants and the seven-phase procedure remain required.

## SHA-256

- `bim-acceptance-runner.mjs`: `836921fa6bd14fa2abbfe92f9308188f9f5c624c23378989b85fd5c0cc3cc900`
- `bim-acceptance-runner.test.mjs`: `cb555cb0385c89c1baf19f783a24188f1545ff19273f85d71e5786c88ccc2b9b`

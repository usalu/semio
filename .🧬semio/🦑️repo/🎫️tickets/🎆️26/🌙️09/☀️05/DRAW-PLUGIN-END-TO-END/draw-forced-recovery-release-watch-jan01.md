# Run the portable recovery journey on the verified candidate

The release watcher can now run a dedicated forced-recovery journey after the canonical stage reports success. This mode verifies the candidate against the current workspace and producer artifacts before serving it on a local port. It passes both the version and manifest digest to the browser probe and propagates probe failures. The full acceptance invocation and its promotion receipt remain separate while this new browser path is being verified.

All four runner tests passed (`20270101T045838972Z-79201-kuhn5c`). The added regression proves the runner waits for the stage, verifies the candidate before serving, and passes both exact pins to the intended browser script. Before the new mode, the same test failed because the watcher did not accept the requested journey (`20270101T045829588Z-74665-pfpgy8`).

The separate browser job is running as `20270101T045842361Z-81521-sfqzjw` and waiting for stage `20270101T044815373Z-89545-924zn6`. The real Pages journey still needs a production candidate. [Portable recovery browser fixture](draw-portable-recovery-browser-jan01.md)

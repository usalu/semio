# Play Replay HTTP Routing

The release replay seeded a private instance from the verified release cohort, but the Play Vite server's static HTTP route table independently selected the global prototype component root from the server mode. The Vite alias and activation plugin used the private instance, so the first live receipt returned a prototype publication while the verifier compared it with the release publication. The release receipt and source verification remained intact.

The Play static mount builder now receives the same selected module root as the alias and activation plugin. Component modules and the seeded Preview2 and shard support routes resolve to the private instance; the independent font asset retains its own staging root. The instance seed copies the `🪞️vendor` and `🧵️shard` directories from the source module root. Ordinary non-replay serves select their existing mode root.

The schema-backed replay fixture and SQLite route oracle reproduced the old mismatch and passed 155 assertions after the change. No server, browser, release build or publication was started by this change; the live replay must be rerun to validate delivery end to end.

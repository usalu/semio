# Retained playground root capacity

Run16's retained preparation calls `withScriptInvocationCapacityReadyV1` in `🎮️playground/📸️prepared/🟦️.ts` before same-process Cargo preparation. This starts the lazy root request at that point, unlike ordinary React's post-stage activation demand. The same retained flow then owns compiler preparation and builds, support, activation, and the child launch. It cannot safely lose that grant without a separately admitted replacement for its own work.

The run's gate logged admission after 31 seconds with 2050 MiB of the 4096 MiB requested. The invocation receives the actual granted environment; the admission does not establish that the estimate was met. Nested funded work uses existing reservation and shortfall mechanisms. The run proceeded into Cargo preparation after admission and needs no intervention to recover from this particular wait.

A safe future phase split would define and measure a separate preparation reservation, retain it over all in-process preparation that uses it, account for any nested children, release it at a proven boundary, and obtain the activation/serve reservation before that work. No phase-specific peak or sound release boundary has been established here, so no capacity policy or production code was changed.

# Firefox BiDi Startup Under Pressure

The cut8 light panels run was admitted at 1800 MB and then exited with `firefox bidi unreachable` before navigation or a product report. The host warden recorded a verifier-owned headless Firefox process suspended at 12:09:50 CET under memory pressure; the panels timeout was recorded at 12:10:14. The log does not bind that process generation to the panels tag, so this is a temporal indication of startup pressure rather than a proven identity match.

The ticket verifier now allows up to 120 seconds for BiDi startup while Firefox remains alive. Each socket attempt has a two-second bound, failed or timed-out sockets are closed, and a startup failure stops Firefox and cleans its temporary profile. The existing early-child-exit handler and all receipt, scenario, console and report assertions remain in place. The deadline is wall-clock and remains finite even if a process stays suspended.

Three lightweight fake-socket tests passed for rejected and stalled attempts followed by success, terminal timeout and socket closure, and early Firefox exit. Strict isolated TypeScript checking passed for the startup helper, and Bun syntax compilation passed for the verifier. These checks did not start Firefox.

For a separate targeted replay after the current run is terminal, choose a fresh tag and run from this ticket directory, for example:

```zsh
V=d1202cut8-panels-replay BROWSER_SERIAL=1 BROWSER_MEMORY=1800 PAIRS='panels:9533' ./run-actions.sh
```

The replay's own `-panels.status`, `-panels-report.json` and action-runner status must be checked, including the expected Process and Robotic receipt identities. A successful separate replay does not change the already failed complete gate or replace its 19-scenario result.

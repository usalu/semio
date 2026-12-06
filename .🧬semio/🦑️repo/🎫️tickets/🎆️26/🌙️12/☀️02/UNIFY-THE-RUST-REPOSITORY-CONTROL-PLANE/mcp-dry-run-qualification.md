# MCP dry-run qualification

The frozen b9 executable returned success for both generic and Codex dry-runs while its real server refused to initialize because two stage operations lacked policy decisions. The independent subprocess check exercised both profiles with the client pipe held open and recorded an absent initialization phase in each. The same binary returned exit 1 during real startup and named both missing commands.

The corrected Rust launcher constructs the workspace server through the same registration function as stdio serving, emits the measured initialization phase and returns before reading transport bytes. The neutral corpus records the two profiles and phase. The public Bun test checks stdout, exit and registration. The independent Python client holds the pipe open until the process exits, records the phase and checks binary SHA-256 before and after the probes.

The optimized-release qualification command now runs that client before the interface suite. The sealed 95842 source and staged public test sources are ready. The corrected executable still needs to pass this check.

[Independent process test](verify-mcp-dry-run-process.py) · [Release qualification](qualify-release.py) · [Historical observation](🗑️generated/routes/mcp-dry-run-old.json)

Both profiles passed the independent held-open-pipe check on debug executable `491c728a7202eb3938cbd997b67aa986b24142aa0d5897d78e88ece081d27794`. Its standard MCP invocation also passed official SDK verification with 82 tools, 10 stage schema cases, actual lock success, two localized refusals and literal Cargo argument forwarding. A separate global-option ordering exposed an alternate MCP entrypoint. That correction is under independent qualification. [Held-open pipe results](🗑️generated/routes/mcp-dry-run-debug.jsonl) · [SDK results](🗑️generated/routes/mcp-stage-sdk-green.log)

The rollout gate now binds the held-open-pipe result, native MCP capability matrix and official Stage SDK to the same executable receipt as the original interface tests. Activation requires all 16 interface groups and all 11 planner groups. The physical Stage qualification fixture successfully exercised the sealed 95842 policy and Stage parser against the frozen debug executable. [Staged SDK proof](🗑️generated/routes/mcp-stage-sdk-sealed-input-debug.log)

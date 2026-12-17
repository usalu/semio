# Component Lifecycle Matrix

The runner reuses `component-roster.py` for the registry and staged-model integrity checks, and `🐍️probe-flow.py` for the actual stdio MCP session. It retains one row per publisher, including missing and blocked models. It selects a declared editor whose artifact kind identifies exactly one editor in that model. A passing row requires all four real replies: create with the selected plugin and app, open with the same bound session, successful validation, and nonempty base64 pack and SPR with matching byte counts. Other editors, commands, and mounted windows remain explicitly untested.

From the checkout root, inspect readiness without starting a gateway:

```sh
repo tools exec --light python3 -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/component-lifecycle.py'
```

Run one staged publisher using an existing native gateway binary:

```sh
repo tools exec --light python3 -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/component-lifecycle.py' --run --plugin note --binary '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated/target/debug/semio-os-mcp'
```

Omit `--plugin note` to attempt every staged model. The exit code is nonzero if any selected publisher is missing, blocked or fails; each run writes its own matrix, calls, replies, stderr and workspace below `🗑️generated`. `--timeout` sets the per-model deadline in seconds.

Use `--plugin stdio-text --app 's.stdio.json@rfc8259/i-json#editor'` to select an exact editor whose bare kind is shared. The fixture verifies that the request selects the editor ID and the reopened artifact reports the canonical artifact kind and the same app.

The fixture tests passed without starting a gateway. A roster-only run found 75 publishers, 73 without a staged model and two staged but not run. No live lifecycle was run by this matrix during its implementation.

The runner passed its first live use against the freshly linked native gateway selecting Note. It created and opened the exact `s.note.note@1/*#editor` artifact, validated it, and independently checked the returned 299-byte pack and 237-byte SPR. The saved per-publisher result preserves the other 74 rows. Separate live BIM and Note action probes cover their command behavior.

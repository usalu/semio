# 📬 Fleet inbox routing audit

Live `⚙️operations/🔣️catalog.json` documents `repo fleet agents inbox [--all]`, and `🚢️fleet-status/⌨️command/🟦️.ts` dispatches `agents` to `📮️agent-mesh/⌨️command/🟦️.ts`. That implementation flushes and receives messages, selects unread messages for the reader, prints them, and marks them read. The notification comes independently from `📮️agent-mesh/🧬️schema/🔣️.json` via `🔔️notice/🟦️.ts`.

The installed `repo fleet agents --help` instead printed a fleet synopsis without `agents`, matching the observed unknown-subcommand refusal. This establishes a selected CLI/routing mismatch with the live implementation, but not its exact version or promotion cause. No documented standalone binary route was verified; the source entry is an exported function. Verify a correctly promoted/installed current dispatcher before using the advertised command. No inbox content was read, marked, or sent in this audit.

# Fleet inbox route audit

Receipt `20261229T191525298Z-77345-kp4acj` advertises `repo fleet agents inbox`, but the installed fleet CLI rejects `agents`; `repo agents` exposes only `write` and `check`. The authored operations catalog declares the fleet inbox, so the notice and installed CLI are out of sync.

The authored inbox is not a read-only alternative: `📮️agent-mesh/⌨️command/🟦️.ts:65` calls `readAgentMessageV1`, and `📮️agent-mesh/🛰️service/🟦️.ts:94` marks messages read and publishes a signed read receipt. Reader identity derives from agent/session environment variables or falls back to `person` (`📮️agent-mesh/📬️mailbox/🟦️.ts:7`), and the identity associated with the notice was not established. No inbox contents were accessed, so no BIM handoff can be confirmed.

A supported installed, scoped, read-only inbox route was not established. Align the advertised command with the installed fleet interface and provide an explicitly scoped, non-mutating inspection operation if this workflow requires one.

# Agent bridge interruption repair — 2026-12-13

The shared bridge module lacked `interruptConversation`, although the socket close handler imports it. A direct real module import failed before the repair. The existing gateway-restart hook law specifies that running and cancelling tool calls become failed with the supplied connection-loss reason, and streaming replies stop streaming; completed entries and pending approvals retain their existing values. The repair preserves object identity when nothing changes.

`updateConversationEntry` previously updated every row sharing an ID. Gateway identifiers are reused on restart, so it now updates only the newest matching row, preserving earlier conversations. The existing real React hook test exercises both interruption and reuse.

Verification: the exact AgentBridge lifecycle test file passed 8/8 under isolated registered Vitest with jsdom; `agent-bridge-interruption.test.ts` passed 1 test / 5 assertions against `agent-bridge-interruption.json` and an independent SQLite JSON query; `repo limits` passed the changed shared module. No application lifecycle or build was started.

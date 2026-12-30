# Fleet agent inbox ingress review

The authored notice in `📮️agent-mesh/🔔️notice/🟦️.ts:6` counts locally unread messages for the selected agent identity and advertises `repo fleet agents inbox`. The live authored command route in `📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts:57` dispatches agents to `📮️agent-mesh/⌨️command/🟦️.ts:65`; the command catalog also declares it. This is implemented in the source tree, not simply missing source. The observed installed CLI rejection was not independently isolated to a particular sealed dispatcher or upstream parser in this review.

The authored inbox ingress flushes the outbox, receives messages, displays up to 20, and marks them read through the service. It therefore is not a read-only operation and can produce outgoing delivery or read receipts. The hook ingress likewise marks messages read. No alternative supported read-only CLI or MCP ingress was identified, and no mailbox contents were inspected or messages sent.

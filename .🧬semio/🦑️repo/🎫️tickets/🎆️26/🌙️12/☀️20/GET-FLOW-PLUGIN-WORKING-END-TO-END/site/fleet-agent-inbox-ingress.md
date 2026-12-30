# Fleet agent inbox ingress

The notification owner `🧰️framework/🛍️products/🦑️repo/🔨️modules/📮️agent-mesh/🔔️notice/🟦️.ts` calls `unreadAgentMessagesV1` on already-delivered local mailbox files with the current reader identity. The advertised inbox command (`…/⌨️command/🟦️.ts`) also flushes the outbox, receives messages, and marks each read with a receipt; it is not read-only. The installed binary rejects that subcommand.

For local already-delivered messages without receiving or acknowledging, from the workspace root use:

```sh
/Users/ueli/.local/share/semio/repo/g/d9aaa87b8019955071c64658f8157704da198a26647ae07c1327bf03431d1ee4/repo tools exec --light bun -- -e 'import {readAgentFileV1,agentReaderV1,unreadAgentMessagesV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📮️agent-mesh/📬️mailbox/🟦️.ts"; import {frameAgentMessageV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📮️agent-mesh/🟦️.ts"; const root=process.cwd(), self=readAgentFileV1(root+"/.cache/f/machine.json")?.originId; if(!self)throw Error("missing local fleet identity"); for(const m of unreadAgentMessagesV1(root,self,agentReaderV1(),Date.now()).slice(0,20))console.log(frameAgentMessageV1(m,"en"));'
```

This selects the executing environment's reader, applies the same local unread filter and frames messages as information. The repo tool runner records command output locally. The command was not run and no message content was read, sent, received or acknowledged in this review. Read-only source runs `20261229T215452729Z-18650-ioa62z` and `20261229T215505386Z-20658-e0m2m9`.

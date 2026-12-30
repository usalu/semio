"""🔎 Prove current host-ingress change and rebase aa refusal handling."""
import difflib, hashlib, json
from pathlib import Path
ticket=Path(__file__).parent
root=ticket.parents[6]
stage=ticket/'🗑️generated/aa/06'
data=json.loads((stage/'stage.json').read_text())
path=next(k for k in data['objects'] if k.endswith('🚀️program-dispatch/🟦️.ts'))
live=(root/path).read_text()
overlay=(stage/'objects'/data['objects'][path]).read_text()
sha=lambda s:hashlib.sha256(s.encode()).hexdigest()
edits=[
 ('import { browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";', 'import { commandHostIngressAvailableV1 } from "../../../📨️program-invocation/required-host-ingress.ts";\nimport { browserInvocationDefinitionV1, browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";'),
 ('  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");', '  if (action.commandAddress) {\n    const command = browserInvocationDefinitionV1({ address: action.commandAddress, arguments: {} }, targetSession);\n    if (!commandHostIngressAvailableV1(command, null)) return refuse("not-applied", "command.host-ingress-unavailable");\n  }\n  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");'),
]
assert sha(live)=='714e7dc0c62541794a98ba59567a653912d7e9625461786bdbfa306095c18ddb'
prior=live
for before,after in reversed(edits):
 assert prior.count(after)==1
 prior=prior.replace(after,before)
assert sha(prior)==data['bases'][path]
proposed=overlay
for before,after in edits:
 assert proposed.count(before)==1
 proposed=proposed.replace(before,after)
diff=''.join(difflib.unified_diff(live.splitlines(True),proposed.splitlines(True),fromfile='current-live/'+path,tofile='proposed/'+path))
report=f'''# Program dispatch drift 16:41

## `{path}`

aa base SHA-256 `{data['bases'][path]}`; aa proposed SHA-256 `{data['objects'][path]}`; current live SHA-256 `{sha(live)}`; proposed SHA-256 `{sha(proposed)}`. Reversing only the host-ingress imports and early command-address gate from live reproduces aa base exactly. The new placement checks declared command ingress before acquiring typed-operation/source work and preserves the current refusal code. Rebase retains that complete owner change and adds only aa refusal-notification intent. This supersedes the earlier later-invocation check; do not carry that obsolete placement. The staged input ledger provides `inputRefusalToldV1`; apply after its availability and verify the full final cut before release.

```diff
{diff.rstrip()}
```
'''
(ticket/'program-dispatch-drift-1641.md').write_text(report)

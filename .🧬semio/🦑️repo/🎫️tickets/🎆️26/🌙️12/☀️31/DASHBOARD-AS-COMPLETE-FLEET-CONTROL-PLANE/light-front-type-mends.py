#!/usr/bin/env python3
"""🩹️ The five type errors of light front A (type check of 31 December, 19:42), each mended exactly once in stage A."""
import os
B=os.path.expanduser("~/.local/share/semio/the-light-front-is-the-only-way-stage/tree/")+"🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/"
def mend(p,*pairs):
    t=open(B+p,encoding="utf8").read()
    for a,b in pairs:assert t.count(a)==1,(p,a,t.count(a));t=t.replace(a,b)
    open(B+p,"w",encoding="utf8").write(t);print("mended",p)
mend("🪶️front/🟦️.ts",
 ("type Policy=typeof MCP_FRONT_POLICY_V1;",'type Policy=typeof MCP_FRONT_POLICY_V1&Pick<typeof MCP_PREPARED_POLICY_V1,"failurePausesMilliseconds"|"stallMilliseconds">;'),
 ("const policy={...MCP_FRONT_POLICY_V1,...ports.policy}","const{failurePausesMilliseconds,stallMilliseconds}=MCP_PREPARED_POLICY_V1,policy:Policy={...MCP_FRONT_POLICY_V1,failurePausesMilliseconds,stallMilliseconds,...ports.policy}"),
 ("const pauses=policy.failurePausesMilliseconds??MCP_PREPARED_POLICY_V1.failurePausesMilliseconds;","const pauses=policy.failurePausesMilliseconds;"),
 ("(policy.stallMilliseconds??MCP_PREPARED_POLICY_V1.stallMilliseconds)","policy.stallMilliseconds"))
mend("🚪️gateway/🟦️.ts",("this.failure = undefined;",'this.failure = "";'))
mend("🪶️front/📊️tally/🟦️.ts",("  else next.startMs.push(","  else if(event.kind===\"served\")next.startMs.push("))

"""H278: adds the `claim` dispatch next to the `session` dispatch of the staged build script. usage: python3 edit-script.py <script.ts>"""
import sys
p=sys.argv[1];s=open(p,encoding="utf8").read()
i=s.index('  if(diagnostic[0]==="session")');j=s.index("\n",i);line=s[i:j]
new=line.replace('"session"','"claim"',1).replace("runSessionCommandV1","runClaimCommandV1").replace("./🪪️agent-sessions/⌨️command/🟦️.ts","./🏷️claims/⌨️command/🟦️.ts")
assert new!=line and 'diagnostic[0]==="claim"' not in s
open(p,"w",encoding="utf8").write(s[:j]+"\n"+new+s[j:])

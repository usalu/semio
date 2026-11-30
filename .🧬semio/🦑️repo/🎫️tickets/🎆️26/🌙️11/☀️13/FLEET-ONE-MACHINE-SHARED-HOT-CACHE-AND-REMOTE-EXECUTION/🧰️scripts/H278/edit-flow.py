"""H278: `repo land` warns for every path of the changeset that another live agent claimed. usage: python3 edit-flow.py <land/🧭️flow/🟦️.ts>"""
import sys
p=sys.argv[1];s=open(p,encoding="utf8").read()
def once(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)
s=once(s,'import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";','import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";\nimport {landClaimLinesV1,type LandClaimsPortV1} from "../🛎️claims/🟦️.ts";')
s=once(s,'running?:()=>Promise<readonly LandRunningV1[]|undefined>}>;','running?:()=>Promise<readonly LandRunningV1[]|undefined>;claims?:LandClaimsPortV1}>;')
s=once(s,'  if(problems.length)return done("refused",{reason:problemLines(problems).join("\\n")});\n','  if(problems.length)return done("refused",{reason:problemLines(problems).join("\\n")});\n  for(const line of landClaimLinesV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),language,now(),ports.claims))notice(line);\n')
open(p,"w",encoding="utf8").write(s)

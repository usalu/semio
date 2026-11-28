import sys,os,re,shutil
P=sys.argv[1]; v=sys.argv[2]
for old in os.listdir(P):
    if re.match(r'^(s|r)\d+-',old) or re.match(r'^(lib|syn|real)\d+\.ts$',old): 
        p=os.path.join(P,old); shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
for n in ("lib","syn","real"):
    t=open(os.path.join(P,n+".ts")).read().replace('"./lib.ts"','"./lib%s.ts"'%v)
    open(os.path.join(P,"%s%s.ts"%(n,v)),"w").write(t)
for p in ["d1","d2","m3","r3","rs","l3"]:
    for kind,mod in (("s","syn"),("r","real")):
        d=os.path.join(P,"%s%s-%s"%(kind,v,p)); os.makedirs(d,exist_ok=True)
        open(os.path.join(d,"🟦️.test.ts"),"w").write('import {test} from "bun:test";\nimport {main} from "../%s%s.ts";\ntest("h171 %s v%s %s",async()=>{throw new Error("\\n=====H171\\n"+await main("%s")+"\\n=====END");},290000);\n'%(mod,v,mod,v,p,p))

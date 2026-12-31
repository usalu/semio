#!/usr/bin/env python3
"""🪶️ Puts the two test mends into a stage of the light front, each exactly once: the stand-in that holds a retained image keeps its lock objects (a dropped one is closed by the clean-up while the process lives), and the observation test waits until the newest complete publication is served, at most 10 s, instead of a fixed 40 ms. Usage: light-front-mends.py <stage name>"""
import hashlib,json,os,sys
S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";L=os.path.expanduser("~/Documents/semio/");M="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/"
d=json.load(open(S+"stage.json",encoding="utf8"))
def mend(p,pairs):
    q=S+"tree/"+p;live=L+p
    if not os.path.exists(q):
        t=open(live,encoding="utf8").read();d["bases"][p]=hashlib.sha256(t.encode()).hexdigest()
    else:t=open(q,encoding="utf8").read()
    for a,b in pairs:
        assert t.count(a)==1,(p,a,t.count(a));t=t.replace(a,b)
    os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t);print("mended",p[len(M):])
mend(M+"📡️stdio/📦️component-models/🧪️tests/👶️holder.ts",[
 ("takes the claims it is given and holds them until it is killed.","takes the claims it is given and keeps their leases until it is killed; a lease nobody refers to is closed by the garbage collector while the process still lives."),
 ("for(const claim of JSON.parse(process.argv[2]!))await claimMcpResourceV1(claim,new AbortController().signal);","const leases:Awaited<ReturnType<typeof claimMcpResourceV1>>[]=[];\nfor(const claim of JSON.parse(process.argv[2]!))leases.push(await claimMcpResourceV1(claim,new AbortController().signal));\nprocess.once(\"SIGTERM\",()=>{for(const lease of leases)lease.release();process.exit(0);});")])
mend(M+"🧪️tests/🔭️publication-observe/🟦️.ts",[
 ("      const serving = (): void => {","      /** ⏳️ Waits until the newest complete publication is served, at most 10 s: a swap copies and hashes, so its time belongs to the machine's load. */\n      const swapped = async (): Promise<void> => { await settle(); for (const end = Date.now() + 10000; served.at(-1) !== oracle.at(-1) && Date.now() < end;) await settle(20); await settle(); };\n      const serving = (): void => {"),
 ("else if (step.observe) { trigger(); await settle(); }","else if (step.observe) { trigger(); await swapped(); }"),
 ("else if (step.wait) await settle();","else if (step.wait) await swapped();")])
json.dump(d,open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(len(d["bases"]),"files")

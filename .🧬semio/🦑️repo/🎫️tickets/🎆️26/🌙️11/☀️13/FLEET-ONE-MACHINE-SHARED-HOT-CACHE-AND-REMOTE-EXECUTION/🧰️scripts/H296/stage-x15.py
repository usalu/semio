import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
OFF="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H296/stage-x15"
files={
 "adm":OFF+"🚦️admission/🟦️.ts",
 "gjson":OFF+"🧪️tests/🚪️gate/🔣️.json",
 "gpy":OFF+"🧪️tests/🚪️gate/🐍️.py",
 "gts":OFF+"🧪️tests/🚪️gate/🟦️.ts",
}
shutil.rmtree(SP,ignore_errors=True)
bases={}
for k,rel in files.items():
    src=os.path.join(ROOT,rel);b=os.path.join(SP,"base",rel);t=os.path.join(SP,"tree",rel)
    os.makedirs(os.path.dirname(b),exist_ok=True);os.makedirs(os.path.dirname(t),exist_ok=True)
    shutil.copyfile(src,b);shutil.copyfile(src,t)
    bases[rel]=hashlib.sha256(open(src,"rb").read()).hexdigest()
def sub(rel,old,new,count=1):
    p=os.path.join(SP,"tree",rel);s=open(p,encoding="utf8").read()
    assert s.count(old)>=1,(rel,old[:60]);
    assert count==0 or s.count(old)==count,(rel,old[:60],s.count(old))
    open(p,"w",encoding="utf8").write(s.replace(old,new))
A=files["adm"]
sub(A,'export type OffloadAdmissionV1=Readonly<{verdict:"admit"|"wait";reason:HostReasonV1;atMs:number}>;',
 'export type OffloadAdmissionV1=Readonly<{verdict:"admit"|"wait"|"loaded";reason:HostReasonV1;atMs:number}>;\n'
 '/** 🔥️ Whether the machine already carries more than its CPU ceiling (the one-minute load plus the one job a unit adds against `perCoreCeiling` per core): the host-capacity decision always admits one more job of an idle ledger, so it never says so, and a machine at load 33 on 10 cores kept 86 % of its units local (measured per origin over 24 h). `null` (a platform without a load average) is never loaded. Pure and language-agnostic; the vectors of the gate tests hold its table. @see ../🧪️tests/🚪️gate/🔣️.json */\n'
 'export function offloadHostLoadedV1(load:number|null,cores:number,perCoreCeiling:number,cpuPerJob:number):boolean{return load!==null&&load+cpuPerJob>perCoreCeiling*cores;}')
sub(A,'/** 🚦️ Asks the single admission decision of the host (`evaluateHostCapacityV1`) about one more unit: a sample of the machine, an empty ledger (what is committed by other builds already shows in the sample\'s free memory, swap, pressure and load) and one waiting request for one job of the unit\'s size. `wait` means the unit would queue here. */',
 '/** 🚦️ Asks the single admission decision of the host (`evaluateHostCapacityV1`) about one more unit: a sample of the machine, an empty ledger (what is committed by other builds already shows in the sample\'s free memory, swap, pressure and load) and one waiting request for one job of the unit\'s size. `wait` means the unit would queue here; `loaded` that the host admits it but the machine is already past its CPU ceiling (`offloadHostLoadedV1`), so the unit is offered to a machine with headroom now and compiles here only when none has. */')
sub(A,' return Object.freeze({verdict:decision.verdict,reason:decision.reason,atMs:now});\n}',
 ' return Object.freeze(decision.verdict==="admit"&&offloadHostLoadedV1(host.load,host.cores,policy.load.perCoreCeiling,request.cpuPerJob)?{verdict:"loaded" as const,reason:"load" as const,atMs:now}:{verdict:decision.verdict,reason:decision.reason,atMs:now});\n}')
sub(A,'host:()=>Promise<"admit"|"wait">;broker:','host:()=>Promise<"admit"|"wait"|"loaded">;broker:')
sub(A,'let hostVerdict:"admit"|"wait"|undefined;\n if(await input.localSlot(0)){hostVerdict=await input.host();if(hostVerdict!=="wait")return{offload:false,queue:false,reason:"local-slot"};}',
 'let hostVerdict:"admit"|"wait"|"loaded"|undefined;\n if(await input.localSlot(0)){hostVerdict=await input.host();if(hostVerdict==="admit")return{offload:false,queue:false,reason:"local-slot"};}')
sub(A,'unless the host would make the unit wait: a memory-pressured or overloaded machine offers','unless the host would make the unit wait or is past its CPU ceiling (`loaded`): a memory-pressured or overloaded machine offers')
J=files["gjson"]
p=os.path.join(SP,"tree",J);d=json.load(open(p,encoding="utf8"))
d["version"]=5
d["description"]=d["description"]+" `host` is `admit`, `wait` (the unit would queue here: memory, swap, pressure) or `loaded` (admitted, but the machine is past its CPU ceiling: a free slot does not keep a worthy unit, it is offered to a machine with headroom now and queues only when `host` says `wait`). `loadCases` is the table of `offloadHostLoadedV1`: loaded when `load + cpuPerJob > perCoreCeiling * cores`, never when the platform reports no load."
def case(name,slotNow,worth,host,broker,offload,queue,reason,asked,door=False,sq=0,slotWait=True):
    return {"name":name,"mode":"distribute","slotNow":slotNow,"slotWait":slotWait,"expensive":False,"fits":False,"door":door,"worth":worth,"slotQueueMilliseconds":sq,"host":host,"broker":broker,"offload":offload,"queue":queue,"reason":reason,"asked":asked}
d["cases"]+= [
 case("a free local slot does not keep a worthy unit on a machine past its CPU ceiling: it is offered where another machine has headroom now and is not queued",True,"worth","loaded","admit",True,False,"headroom",["expensive","slot-now","host","worth","slot","broker"]),
 case("a machine past its CPU ceiling still keeps a unit cheaper than the round trip",True,"cheap","loaded","admit",False,False,"cheap",["expensive","slot-now","host","worth"]),
 case("a machine past its CPU ceiling offers an unmeasured unit at once instead of waiting for a slot to measure it",True,"unmeasured","loaded","admit",True,False,"headroom",["expensive","slot-now","host","worth","slot","broker"]),
 case("a machine past its CPU ceiling whose broker would make the unit wait queues it on the fleet",True,"worth","loaded","wait",True,True,"broker-wait",["expensive","slot-now","host","worth","slot","broker"]),
]
d["loadCases"]=[
 {"name":"a calm machine","load":3.0,"cores":10,"perCoreCeiling":2,"cpuPerJob":1,"loaded":False},
 {"name":"exactly one job below the ceiling","load":19.0,"cores":10,"perCoreCeiling":2,"cpuPerJob":1,"loaded":False},
 {"name":"the job would reach past the ceiling","load":19.5,"cores":10,"perCoreCeiling":2,"cpuPerJob":1,"loaded":True},
 {"name":"the coordinator at its measured mean load","load":33.6,"cores":10,"perCoreCeiling":2,"cpuPerJob":1,"loaded":True},
 {"name":"a platform without a load average is never loaded","load":None,"cores":10,"perCoreCeiling":2,"cpuPerJob":1,"loaded":False},
 {"name":"fewer cores lower the ceiling","load":7.5,"cores":4,"perCoreCeiling":2,"cpuPerJob":1,"loaded":True},
 {"name":"a heavier job needs more room","load":18.0,"cores":10,"perCoreCeiling":2,"cpuPerJob":3,"loaded":True},
]
json.dump(d,open(p,"w",encoding="utf8"),ensure_ascii=False,indent=2)
Y=files["gpy"]
sub(Y,'    pressured = row["slotNow"] and row["host"] == "wait"\n    if row["slotNow"] and not pressured: return (False, False, "local-slot")',
 '    if row["slotNow"] and row["host"] == "admit": return (False, False, "local-slot")')
sub(Y,'request = json.load(sys.stdin)\nprint(json.dumps([list(gate(row, request["threshold"])) for row in request["rows"]]))',
 'def loaded(row):\n    return row["load"] is not None and row["load"] + row["cpuPerJob"] > row["perCoreCeiling"] * row["cores"]\n\nrequest = json.load(sys.stdin)\nprint(json.dumps({"gate": [list(gate(row, request["threshold"])) for row in request["rows"]], "loaded": [loaded(row) for row in request.get("loads", [])]}))')
T=files["gts"]
sub(T,'import { offloadGateV1, readOffloadOverheadV1,','import { offloadGateV1, offloadHostLoadedV1, readOffloadOverheadV1,')
sub(T,'host: async () => { asked.push("host"); return row.host as "admit" | "wait"; }','host: async () => { asked.push("host"); return row.host as "admit" | "wait" | "loaded"; }')
sub(T,'for (const host of ["admit", "wait"])','for (const host of ["admit", "wait", "loaded"])')
sub(T,'input: JSON.stringify({ threshold: OFFLOAD_POLICY_V1.limits.queueThresholdMilliseconds, rows })','input: JSON.stringify({ threshold: OFFLOAD_POLICY_V1.limits.queueThresholdMilliseconds, rows, loads: vectors.loadCases })')
sub(T,'  const model = JSON.parse(result.stdout) as [boolean, boolean, string][];','  const parsed = JSON.parse(result.stdout) as { gate: [boolean, boolean, string][]; loaded: boolean[] }, model = parsed.gate;\n  for (const [index, row] of vectors.loadCases.entries()) {\n    expect(offloadHostLoadedV1(row.load, row.cores, row.perCoreCeiling, row.cpuPerJob), row.name).toBe(row.loaded);\n    expect(parsed.loaded[index], row.name).toBe(row.loaded);\n  }')
st={"version":1,"id":"stage-x15","lane":"H296","title":"Offload gate: a machine past its CPU ceiling no longer keeps a worthy unit for a free slot (host verdict loaded, offered where another machine has headroom now)","bases":bases,"deletes":[]}
json.dump(st,open(os.path.join(SP,"stage.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
print(len(bases),SP)

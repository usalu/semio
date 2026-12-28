"""Applies the integration of the Cargo probe to the two shared files of the readiness role in a stage: `python3 -I cargo-probe-integrate.py <stage> <source-stage>...`. Each shared file is taken from the last source stage that holds it (else the live tree), patched, and recorded in the stage with that content as its base. Refuses when an anchor is not there exactly once."""
import hashlib,json,os,sys
live="/Users/ueli/Documents/semio"
target,sources=sys.argv[1],sys.argv[2:]
ready="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/"
code,contract,tests=ready+"🟦️.ts",ready+"🧬️schema/🔣️.json",ready+"🩹️degraded/🔬️probe/🦀️cargo/"
def read(path):
    for stage in reversed(sources):
        staged=os.path.join(stage,"tree",path)
        if os.path.isfile(staged): return open(staged,encoding="utf-8").read()
    return open(os.path.join(live,path),encoding="utf-8").read()
def sub(text,old,new):
    if text.count(old)!=1: sys.exit(f"anchor found {text.count(old)} times: {old[:90]}")
    return text.replace(old,new)
before={path:read(path) for path in (code,contract)}

text=before[code]
text=sub(text,'import {createReadyProbesV1} from "./🩹️degraded/🔬️probe/🟦️.ts";\n','import {createReadyProbesV1} from "./🩹️degraded/🔬️probe/🟦️.ts";\nimport {createReadyCargoProbeV1,createReadyCargoReportV1,type ReadyCargoRecordV1} from "./🩹️degraded/🔬️probe/🦀️cargo/🟦️.ts";\n')
text=sub(text,"READY_DEGRADED_POLICY_V1,readyDegradedBlockedV1,","READY_DEGRADED_POLICY_V1,readyCargoQuestionedV1,readyDegradedBlockedV1,")
text=sub(text,"probes?():Readonly<Record<string,string|null>>|undefined;offered?():readonly string[];","probes?():Readonly<Record<string,string|null>>|undefined;cargo?(wanted:boolean):ReadyCargoRecordV1|undefined;offered?():readonly string[];")
text=sub(text," const inherited=ports.offered?.();\n"," const inherited=ports.offered?.();\n let cargoProven=inherited?.includes(\"cargo\")===true;\n")
old="   degradedNow=readyDegradedV1({stages:stages.map(stage=>({name:stage.name,current:done[stage.name]===stage.digest})),"
start=text.index(old) if text.count(old)==1 else sys.exit("anchor of the verdict")
end=text.index("\n",start)
line=text[start:end]
line=sub(line,"   degradedNow=readyDegradedV1({","   const degradedInput={")
line=sub(line,"...hold===undefined?{}:{hold,probes:probed,offered:inherited}});","offered:[...(inherited??[]).filter(name=>name!==\"cargo\"),...cargoProven?[\"cargo\"]:[]],...hold===undefined?{}:{hold,probes:probed}};")
line+=("\n   const cargoRecord=ports.cargo?.(readyCargoQuestionedV1(degradedInput));\n"
 "   degradedNow=readyDegradedV1({...degradedInput,...cargoRecord===undefined?{}:{cargo:cargoRecord}});\n"
 "   if(cargoRecord?.outcome===\"passed\"||stages.every(stage=>state.stages[stage.name]?.digest===stage.digest))cargoProven=true;else if(cargoRecord?.outcome===\"failed\")cargoProven=false;")
text=text[:start]+line+text[end:]
text=sub(text,"const until=ports.now()+remaining,seen=JSON.stringify(holds),proven=JSON.stringify(probed);","const until=ports.now()+remaining,seen=JSON.stringify(holds),proven=JSON.stringify(probed),compiled=JSON.stringify(cargoRecord);")
text=sub(text,"(hold===undefined||JSON.stringify(ports.probes?.())===proven)){","(hold===undefined||JSON.stringify(ports.probes?.())===proven)&&(cargoRecord===undefined||JSON.stringify(ports.cargo?.(true))===compiled)){")
text=sub(text,"  probes:createReadyProbesV1({root:input.root,environment:input.environment,repo:()=>readyRepoBinaryV1(input.home??homedir(),input.environment)}),\n",
 "  probes:createReadyProbesV1({root:input.root,environment:input.environment,repo:()=>readyRepoBinaryV1(input.home??homedir(),input.environment)}),\n  cargo:createReadyCargoProbeV1({root:input.root,environment:input.environment,repo:()=>readyRepoBinaryV1(input.home??homedir(),input.environment),say:input.say,report:createReadyCargoReportV1({root:input.root,origin:input.origin,say:input.say}),...input.signal===undefined?{}:{signal:input.signal}}),\n")
after={code:text}

probe=json.load(open(os.path.join(target,"tree",tests+"🧬️schema/🔣️.json"),encoding="utf-8"))["definitions"]
names={"Check":"CargoCheck","Missing":"CargoMissing","Outcome":"CargoOutcome","Code":"CargoCode","Dependencies":"CargoDependencies","Starved":"CargoStarved","Unproven":"CargoUnproven","Note":"CargoNote","Record":"CargoRecord"}
def renamed(value):
    if isinstance(value,dict): return {key:("#/definitions/"+names[item.rsplit("/",1)[1]] if key=="$ref" else renamed(item)) for key,item in value.items()}
    return [renamed(item) for item in value] if isinstance(value,list) else value
definitions="".join(f'    "{new}": {json.dumps(renamed(probe[old]),ensure_ascii=False)},\n' for old,new in names.items())
text=sub(before[contract],'    "Degraded": {\n',definitions+'    "Degraded": {\n')
head=text.index('    "Degraded": {\n');mark='"properties": {';at=text.index(mark,head)+len(mark)
after[contract]=text[:at]+'"cargo": {"$ref": "#/definitions/CargoRecord"}, '+text[at:]
json.loads(after[contract])

manifest=json.load(open(os.path.join(target,"stage.json"),encoding="utf-8"))
for path,text in after.items():
    under=before[path].encode();digest=hashlib.sha256(under).hexdigest()
    for copy,data in ((os.path.join(target,"base",path),under),(os.path.join(target,"base",digest),under),(os.path.join(target,"tree",path),text.encode())):
        os.makedirs(os.path.dirname(copy),exist_ok=True)
        open(copy,"wb").write(data)
    manifest["bases"][path]=digest
json.dump(manifest,open(os.path.join(target,"stage.json"),"w",encoding="utf-8"),ensure_ascii=False,indent=2)
print("integrated into",target)

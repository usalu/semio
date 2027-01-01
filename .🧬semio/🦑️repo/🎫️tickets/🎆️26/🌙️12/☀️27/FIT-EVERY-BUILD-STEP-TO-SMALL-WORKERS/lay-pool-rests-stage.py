"""🧱 Lays the stage `a-mac-with-unsent-work-pulls-no-graph-stage` from live's text: exact replacements, each must match once. usage, from the checkout root: python3 -I lay-pool-rests-stage.py"""
import hashlib,json,os,shutil,sys
NAME="a-mac-with-unsent-work-pulls-no-graph-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME)
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🏊️pool/"
RESTING=["g1-m02","g1-m03","g1-m06","g1-m08","g1-m11","g1-m17","g1-m20","g1-m22"]
edits={P+"🧬️schema/🔣️.json":[
('    "minimumFreeDiskBytes"\n   ],','    "minimumFreeDiskBytes",\n    "restingOrigins"\n   ],'),
('der dort Dateien ablegt."\n    }\n','der dort Dateien ablegt."\n    },\n    "restingOrigins": {\n     "type": "array",\n     "uniqueItems": true,\n     "items": {"type": "string", "pattern": "^[a-z0-9][a-z0-9-]{0,39}$"},\n     "description": "EN: Machines whose checkout holds work the fleet does not have. They work on no owner of a wave: a stored record is judged against the files of the machine that looks at it, so such a machine takes good records for stale, replaces them with records only it can use, and the others compute them again. An origin leaves the list when its work is sent. DE: Maschinen, deren Checkout Arbeit enthält, die die Flotte nicht hat. Sie bearbeiten kein Projekt einer Welle: Ein gespeicherter Eintrag wird an den Dateien der Maschine gemessen, die ihn ansieht; eine solche Maschine hält gute Einträge für veraltet und ersetzt sie durch solche, die nur sie brauchen kann, und die anderen rechnen sie neu. Eine Maschine verlässt die Liste, wenn ihre Arbeit gesendet ist."\n    }\n'),
('  "minimumFreeDiskBytes": 10737418240\n','  "minimumFreeDiskBytes": 10737418240,\n  "restingOrigins": '+json.dumps(RESTING)+'\n')],
P+"🟦️.ts":[
('/** ⏸️ The target of the owner pool:','/** 🛌️ Whether this machine leaves the waves to the others because its checkout holds work the fleet does not have; a policy without a list lets nobody rest, so the program runs beside either text of the policy while files arrive in any order.\n * @see ./🧬️schema/🔣️.json `restingOrigins` */\nexport const ownerPoolRestsV1=(origin:string,policy:Readonly<{restingOrigins?:readonly string[]}>=poolSchema.policy):boolean=>(policy.restingOrigins??[]).includes(origin);\n\n/** ⏸️ The target of the owner pool:'),
(' const capacity=async(input:Readonly<{children:number;childMegabytes:number}>):Promise<OwnerPoolTargetV1>=>{\n',' const capacity=async(input:Readonly<{children:number;childMegabytes:number}>):Promise<OwnerPoolTargetV1>=>{\n  if(ownerPoolRestsV1(origin))return Object.freeze<OwnerPoolTargetV1>({children:0,reason:"yielding"});\n')],
P+"🧪️tests/🟦️.ts":[
('import{runPool}from"../🟦️.ts";\n','import{ownerPoolRestsV1,runPool}from"../🟦️.ts";\nimport policy from"../🧬️schema/🔣️.json"with{type:"json"};\nimport{validateJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";\n')]}
tail="""
test("the authored policy is closed under its schema and no coordinator rests",()=>{
 expect(validateJsonSchemaSubset(policy.definitions.Policy,policy.policy,policy)).toEqual([]);
 expect(policy.policy.restingOrigins.filter(origin=>origin===fixture.cases[0]!.origin)).toEqual([]);
});

for(const item of fixture.resting)test(item.name,()=>{expect(ownerPoolRestsV1(item.origin,item.policy)).toBe(item.rests);});

test("a resting machine runs no child, whatever room it has",async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),targets:unknown[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:policy.policy.restingOrigins[0]??"none",SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,run:async options=>{if(policy.policy.restingOrigins.length>0)targets.push(await(options as {capacity(input:unknown):Promise<unknown>}).capacity({children:2,childMegabytes:800}));}});
 expect(targets).toEqual(policy.policy.restingOrigins.length>0?[{children:0,reason:"yielding"}]:[]);
});
"""
if os.path.exists(S):
 if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
 shutil.rmtree(S)
bases={};os.makedirs(S+"/base")
def put(path,raw,text):
 bases[path]=hashlib.sha256(raw).hexdigest();open(S+"/base/"+bases[path],"wb").write(raw);os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
for path,pairs in edits.items():
 raw=open(path,"rb").read();text=raw.decode()
 for old,new in pairs:
  if text.count(old)!=1:sys.exit(f"{path}: {text.count(old)} matches for {old[:80]!r}")
  text=text.replace(old,new)
 if path.endswith("tests/🟦️.ts"):text=text.rstrip("\n")+"\n"+tail
 if path.endswith(".json"):json.loads(text)
 put(path,raw,text)
path=P+"🧪️tests/🔣️.json";raw=open(path,"rb").read();held=json.loads(raw)
held["resting"]=[{"name":"a listed machine rests","origin":"g1-m06","policy":{"restingOrigins":["g1-m06","g1-m17"]},"rests":True},{"name":"a machine that is not listed pulls","origin":"g1-m07","policy":{"restingOrigins":["g1-m06","g1-m17"]},"rests":False},{"name":"a name that only begins like a listed one is another machine","origin":"g1-m060","policy":{"restingOrigins":["g1-m06"]},"rests":False},{"name":"with an empty list nobody rests","origin":"g1-m06","policy":{"restingOrigins":[]},"rests":False},{"name":"with a policy from before the list nobody rests","origin":"g1-m06","policy":{},"rests":False}]
put(path,raw,json.dumps(held,ensure_ascii=False,indent=2)+"\n")
json.dump({"version":1,"id":NAME,"lane":"agent","title":"A machine whose checkout holds unsent work leaves the graph waves to the others","bases":bases,"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(S)

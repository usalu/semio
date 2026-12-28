"""🏪️ Extends test-state-guard-stage (run after test-state-guard-stage.py): test processes are refused writes below the live fleet store, and a program they start is refused that store."""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/test-state-guard-stage/')
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';B=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/';F=B+'🚧️fence/';U=B+'🧪️tests/🚧️live-state/'
stage=json.load(open(S+'stage.json'));texts={}
def one(path,a,b,count=1):
    if path not in texts:
        if path in stage['bases']:source=S+'tree/'+path
        else:
            source=R+path;data=open(source,'rb').read();h=hashlib.sha256(data).hexdigest();stage['bases'][path]=h;os.makedirs(S+'base',exist_ok=True);open(S+'base/'+h,'wb').write(data)
        texts[path]=open(source,encoding='utf8').read()
    assert texts[path].count(a)==count,(path[-60:],a[:80],texts[path].count(a));texts[path]=texts[path].replace(a,b)

p=F+'🔣️.json'
one(p,' "testSegments":',' "mounts": ["Volumes", "mnt", "media", "net"],\n "storeArgument": "^--(?:fleet-)?store(?:-root)?(?:=(.*))?$",\n "testSegments":')
one(p,' "refused": {',''' "store": {
  "en": "A test process may not write below the fleet store of this machine ({operation}): {path}. Use an invented store below your temporary folder.",
  "de": "Ein Testprozess darf nicht in den Flottenspeicher dieses Rechners schreiben ({operation}): {path}. Nutze einen erfundenen Speicher in deinem temporären Ordner."
 },
 "handed": {
  "en": "A test may not hand the fleet store of this machine to a program it starts ({operation}): {path}. Name an invented store below your temporary folder, or leave the variable unset; an empty value counts as the fleet store.",
  "de": "Ein Test darf den Flottenspeicher dieses Rechners nicht an ein gestartetes Programm übergeben ({operation}): {path}. Nenne einen erfundenen Speicher in deinem temporären Ordner oder setze die Variable nicht; ein leerer Wert gilt als der Flottenspeicher."
 },
 "refused": {''')

p=F+'🟨️.mjs'
one(p,'import {basename,dirname,join,relative,resolve,sep} from "node:path";','import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";')
one(p,'import policy from "./🔣️.json" with {type:"json"};\n','import policy from "./🔣️.json" with {type:"json"};\nimport journal from "../../../../../🏗️build/📜️change-journal/🔣️.json" with {type:"json"};\n')
one(p,'const {realpathSync,readlinkSync,readdirSync,statSync}=fs','const {realpathSync,readFileSync,readlinkSync,readdirSync,statSync}=fs')
one(p,'STATE="SEMIO_MACHINE_STATE_DIRECTORY";\n','STATE="SEMIO_MACHINE_STATE_DIRECTORY",STORE=journal.store.environment;\nconst MOUNTED=new RegExp("^/(?:"+policy.mounts.join("|")+")/[^/]+(?:/|$)","u"),ARGUMENT=new RegExp(policy.storeArgument,"u");\n')
one(p,'/** 🏭️ Whether `program`','''/** 🏪️ The fleet store this machine really uses: `storeRoot` of the machine file of every given checkout, of the live root and of the state directory, as written and with its parent folder resolved. The store itself is never touched, and a parent below a mount is not resolved, so a mount that does not answer cannot hang the start; without a readable machine file there is no store. */
export function liveStoreRootsV1(checkouts,environment=process.env){
 const live=environment[LIVE],state=environment[STATE],out=new Set();
 for(const file of [...[...checkouts,...live?[live]:[]].map(root=>join(root,journal.store.machineFile)),...state?[join(state,relative(".cache",journal.store.machineFile))]:[]])try{
  const {storeRoot}=JSON.parse(readFileSync(file,"utf8"));
  if(typeof storeRoot!=="string"||!isAbsolute(storeRoot))continue;
  const written=resolve(storeRoot),parent=dirname(written);
  out.add(written);
  if(!MOUNTED.test(parent+sep))out.add(join(physical(parent),basename(written)));
 }catch{}
 return [...out];
}

const refusedV1=(key,operation,path)=>Object.assign(new Error(["en","de"].map(language=>policy[key][language].replace("{operation}",operation).replace("{path}",path)).join("\\n")),{code:"SEMIO_LIVE_STATE",path});

/** 🎁️ The refusal of handing the live store to a program: its environment names it (an empty value included), or a store argument does. */
function handedV1(stores,operation,environment,words){
 if(!stores.length)return;
 const values=[environment[STORE],...words.map((word,index)=>{const match=ARGUMENT.exec(word);return match?match[1]??words[index+1]:undefined;})];
 const reaches=value=>value===""||[resolve(value),physical(resolve(value))].some(path=>stores.some(store=>below(store,path)));
 const hit=values.find(value=>value!==undefined&&reaches(value));
 return hit===undefined?undefined:refusedV1("handed",operation,hit===""?stores[0]:resolve(hit));
}

/** 🚼️ Refuses, in a test process, to start a program that is handed the live store. */
function guardStartsV1(stores,holder,keys){
 for(const key of keys)wrap(holder,key,function(original,args){
  const options=args.find(argument=>argument&&typeof argument==="object"&&!Array.isArray(argument));
  const words=[...args.flatMap(argument=>Array.isArray(argument)?argument:typeof argument==="string"?argument.split(/\\s+/u):[]),...options?.cmd??[]].map(String);
  const error=handedV1(stores,key,options?.env??process.env,words);
  if(error)throw error;
  return original.apply(this,args);
 });
}

/** 🏭️ Whether `program`''')
one(p,'module itself (`custody`), in English','module itself (`custody`), every write below `stores` and every start of a program that is handed one of them, in English')
one(p,'export function installLiveStateGuardV1(directories){','export function installLiveStateGuardV1(directories,stores=[]){')
one(p,' const granted=(part,directory,target)=>{\n',' const protectedDirectories=[...directories,...stores.map(store=>["store",store])];\n const granted=(part,directory,target)=>{\n')
one(p,'''  const hits=directories.filter(([,directory])=>below(directory,target)||mode==="remove"&&below(target,directory));''','''  const hits=protectedDirectories.filter(([part,directory])=>below(directory,target)||part==="store"&&below(directory,absolute)||mode==="remove"&&below(target,directory));''')
one(p,'''  const message=["en","de"].map(language=>policy.refused[language].replace("{operation}",operation).replace("{path}",target)).join("\\n");
  return Object.assign(new Error(message),{code:"SEMIO_LIVE_STATE",path:target});
''','''  return refusedV1(hits.some(([part])=>part==="store")?"store":"refused",operation,target);
''')
one(p,''' if(process.versions.bun){
  const {mock}=require("bun:test");
  for(const [name,real] of [["fs",fs],["fs/promises",fs.promises]])''',''' guardStartsV1(stores,childProcess,["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"]);
 if(process.versions.bun){
  const {mock}=require("bun:test");
  for(const [name,real] of [["fs",fs],["fs/promises",fs.promises],["child_process",childProcess]])''')
one(p,'  passEnvironmentV1();\n }else syncBuiltinESMExports();','  passEnvironmentV1();\n  guardStartsV1(stores,Bun,["spawn","spawnSync"]);\n }else syncBuiltinESMExports();')
one(p,'Installs the guard of a test process from what its environment named at start, or from what its parent test process handed down,','Installs the guard of a test process from what its environment and machine file named at start, or from what its parent test process handed down (refusing to start when it was handed the live store), drops an inherited store variable that names the live store,')
one(p,''' if(inherited&&productProgramV1''',''' const handed=inherited&&handedV1(inherited.stores,"start",environment,process.argv.slice(1));
 if(handed)throw handed;
 if(inherited&&productProgramV1''')
one(p,'directories:liveStateDirectoriesV1(checkouts,environment)};\n','directories:liveStateDirectoriesV1(checkouts,environment),stores:liveStoreRootsV1(checkouts,environment)};\n if(!inherited&&handedV1(guard.stores,"start",environment,[]))delete environment[STORE];\n')
one(p,'installLiveStateGuardV1(guard.directories);','installLiveStateGuardV1(guard.directories,guard.stores);')

p=F+'🟨️.d.mts'
one(p,'export function productProgramV1','export function liveStoreRootsV1(checkouts:readonly string[],environment?:Record<string,string|undefined>):string[];\nexport function productProgramV1')
one(p,'directories:readonly (readonly [part:string,directory:string])[]):void;','directories:readonly (readonly [part:string,directory:string])[],stores?:readonly string[]):void;')

p=U+'🔣️.json'
one(p,' "children": ["bun",',''' "store": {
  "writes": [
   {"call": "writeFileSync", "arguments": ["store/v1/origins/w1/head.json", ""], "refused": true},
   {"call": "mkdirSync", "arguments": ["store/v1/origins/w2", {"recursive": true}], "refused": true},
   {"call": "writeFileSync", "arguments": ["temporary/shop/v1/origins/w1/head.json", ""], "refused": true},
   {"call": "rmSync", "arguments": ["store", {"recursive": true, "force": true}], "refused": true},
   {"call": "openSync", "arguments": ["store/v1/origins/w1/head.json", "r"], "refused": false},
   {"call": "writeFileSync", "arguments": ["temporary/beside", "x"], "refused": false}
  ],
  "handed": [
   {"by": "environment", "value": "store", "refused": true},
   {"by": "environment", "value": "store/v1/origins/w1", "refused": true},
   {"by": "environment", "value": "temporary/shop", "refused": true},
   {"by": "environment", "value": "", "refused": true},
   {"by": "environment", "value": "elsewhere", "refused": false},
   {"by": "environment", "value": null, "refused": false},
   {"by": "--store", "value": "store", "refused": true},
   {"by": "--store=", "value": "store/v1", "refused": true},
   {"by": "--store=", "value": "elsewhere", "refused": false}
  ],
  "starters": ["Bun.spawnSync", "spawnSync", "execFileSync", "python"]
 },
 "children": ["bun",''')

p=U+'🔬️probe.mjs'
one(p,'import {spawnSync} from "node:child_process";','import {spawnSync,execFileSync} from "node:child_process";')
one(p,'}else if(mode==="children"){','''}else if(mode==="store"){
 const {writes,handed,starters}=JSON.parse(readFileSync(fixture,"utf8")).store,place=value=>value===null||value===""?value:join(root,value);
 out.writes=[];out.handed=[];out.starters=[];
 for(const row of writes)out.writes.push(await attempt(()=>calls[row.call](...row.arguments.map((value,index)=>index===1?value:at(value)))));
 const program=join(root,"live/tools/📜️reader.mjs");
 mkdirSync(dirname(program),{recursive:true});writeFileSync(program,"");
 const environmentOf=row=>row.by==="environment"&&row.value!==null?{...process.env,SEMIO_FLEET_STORE_ROOT:place(row.value)}:{...process.env};
 const argumentsOf=row=>row.by==="--store"?["--store",place(row.value)]:row.by==="--store="?["--store="+place(row.value)]:[];
 for(const row of handed)out.handed.push(await attempt(()=>Bun.spawnSync([process.execPath,program,...argumentsOf(row)],{env:environmentOf(row)})));
 const env={...process.env,SEMIO_FLEET_STORE_ROOT:join(root,"store")},starts={"Bun.spawnSync":()=>Bun.spawnSync([process.execPath,program],{env}),spawnSync:()=>spawnSync(process.execPath,[program],{env}),execFileSync:()=>execFileSync(process.execPath,[program],{env}),python:()=>Bun.spawnSync(["python3","-I","-c",""],{env})};
 for(const starter of starters)out.starters.push(await attempt(starts[starter]));
 const late=await Bun.$`${process.execPath} ${program}`.env(env).nothrow().quiet();
 out.start={exit:late.exitCode,said:String(late.stderr)};
}else if(mode==="children"){''')

p=U+'🐍️.py'
one(p,'print(json.dumps([refused(case) for case in cases]))','''def stored(case):
    if case["call"]=="openSync" and case["arguments"][1]=="r": return False
    path=(root/case["arguments"][0]).resolve();store=(root/"store").resolve()
    return path==store or store in path.parents
def handed(row):
    if row["value"] is None: return False
    path=(root/row["value"]).resolve();store=(root/"store").resolve()
    return row["value"]=="" or path==store or store in path.parents
table=json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf8"))["store"]
print(json.dumps({"cases":[refused(case) for case in cases],"writes":[stored(case) for case in table["writes"]],"handed":[handed(row) for row in table["handed"]]}))''')

p=U+'🟦️.test.ts'
one(p,' const oracle=Bun.spawnSync(["python3"',' storing(root);\n const oracle=Bun.spawnSync(["python3"')
one(p,'expect(JSON.parse(oracle.stdout.toString())).toEqual(fixture.cases.map(row=>row.refused));','expect(JSON.parse(oracle.stdout.toString())).toEqual({cases:fixture.cases.map(row=>row.refused),writes:fixture.store.writes.map(row=>row.refused),handed:fixture.store.handed.map(row=>row.refused)});')
one(p,'test("a declared state directory is live as well",','''const machine=(root:string,text:string|null):void=>{mkdirSync(join(root,"live/.cache/f"),{recursive:true});if(text!==null)writeFileSync(join(root,"live/.cache/f/machine.json"),text);};
const storing=(root:string):void=>{mkdirSync(join(root,"store/v1/origins/w1"),{recursive:true});mkdirSync(join(root,"elsewhere"),{recursive:true});writeFileSync(join(root,"store/v1/origins/w1/head.json"),"{}");symlinkSync(join(root,"store"),join(root,"temporary/shop"),"junction");machine(root,JSON.stringify({storeRoot:join(root,"store")}));};

test("the live store of the machine file is never written by a test process and never handed to a program it starts",within(root=>{
 storing(root);
 const answer=probed(root,"store",data),said=(verdicts:string[]):boolean[]=>verdicts.map(verdict=>verdict.startsWith("A test"));
 expect(said(answer.writes)).toEqual(fixture.store.writes.map(row=>row.refused));
 expect(said(answer.handed),answer.handed.join("\\n")).toEqual(fixture.store.handed.map(row=>row.refused));
 expect(answer.handed[0]).toContain(join(root,"store"));
 expect(answer.handed[0]).toContain("Ein Test darf den Flottenspeicher");
 expect(said(answer.starters),answer.starters.join("\\n")).toEqual(fixture.store.starters.map(()=>true));
 expect(answer.start.exit).not.toBe(0);
 expect(answer.start.said).toContain("A test may not hand the fleet store");
 expect(readdirSync(join(root,"store/v1/origins"))).toEqual(["w1"]);
 expect(readFileSync(join(root,"store/v1/origins/w1/head.json"),"utf8")).toBe("{}");
}),60000);

test("an inherited value that names the live store, or an empty one, is dropped at the start of a test process",within(root=>{
 storing(root);
 for(const value of [join(root,"store"),""]){
  const environment={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&name!=="BUN_OPTIONS"&&name!=="NODE_OPTIONS")),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:join(root,"live"),SEMIO_WORKSPACE_ROOT:repositoryCheckoutRootV1(import.meta.dir)!,SEMIO_FLEET_STORE_ROOT:value};
  const run=Bun.spawnSync([process.execPath,"--preload",preload,"-e",'process.stdout.write(String(process.env.SEMIO_FLEET_STORE_ROOT))'],{cwd:tmpdir(),env:environment});
  expect(run.stdout.toString(),run.stderr.toString()).toBe("undefined");
 }
}),60000);

test("an unreadable or absent machine file is no store and no failure",within(root=>{
 for(const text of [null,"{","{}"]){machine(root,text);expect((probed(root,"cases",data).cases as string[])[0]).toStartWith("A test process may not write");}
}),60000);

test("a declared state directory is live as well",''')

p=L+'🏗️build/🚧️limits/⌨️command/🧪️tests/🟦️.ts'
one(p,'SEMIO_FLEET_STORE_ROOT:""','SEMIO_FLEET_STORE_ROOT:undefined',6)

for path,text in texts.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
stage['title']='Test processes are refused every write below the live repository state and the live fleet store, and may not hand that store to a program'
json.dump(stage,open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(texts),'files changed;',len(stage['bases']),'in the stage')

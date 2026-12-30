"""🩹️ Builds `publishing-holds-a-broken-file-stage`: publishing with `SEMIO_REPO_SEAL=promote` holds a broken file at its last proven bytes again. Page section 16. On top of `promotion-survives-an-edit-stage`. Usage: python3 -I publishing-holds-a-broken-file-stage.py"""
import hashlib,json,os,re,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='publishing-holds-a-broken-file-stage';S=H+ID+'/';FIRST='test-copies-never-publish-stage';SURVIVE='promotion-survives-an-edit-stage'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';E=B+'🏛️sealed/';C=B+'🌐️remote-execution/🚀️offload/🔬️checkout-test/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.exists(R+p),p;bases[p]=None;put(p,t)
def current(p,chain):
    text=open(R+p,'rb').read() if os.path.exists(R+p) else None
    for stage in chain:
        held=H+stage+'/stage.json'
        if not os.path.exists(held):continue
        base=json.load(open(held,encoding='utf8'))['bases']
        if p in base and base[p]==(None if text is None else sha(text)):text=open(H+stage+'/tree/'+p,'rb').read()
    return text
def stop(p,what):
    shutil.rmtree(S,ignore_errors=True);raise SystemExit(f"{ID}: the text of {p} does not fit ({what}). Nothing was built: adjust the generator and run it again.")
def read(p):return current(p,[FIRST,SURVIVE])
def save(p,b,t):bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);put(p,t)
def edit(p,*pairs):
    b=read(p);t=b.decode()
    for a,c in pairs:
        if t.count(a)!=1:stop(p,f"{t.count(a)} matches of {a[:70]!r}")
        t=t.replace(a,c)
    save(p,b,t)
def lines(p,match,old,new_,count):
    b=read(p);out=[];n=0
    for line in b.decode().split('\n'):
        if re.search(match,line) and old in line:n+=line.count(old);line=line.replace(old,new_)
        out.append(line)
    if n!=count:stop(p,f"{n} of {count} lines with {old!r}")
    save(p,b,'\n'.join(out))
def again(p,old,new_,count):
    t=open(S+'tree/'+p,encoding='utf8').read()
    if t.count(old)!=count:stop(p,f"{t.count(old)} of {count} places with {old!r}")
    put(p,t.replace(old,new_))
dumps=lambda v:json.dumps(v,ensure_ascii=False,indent=1)+'\n'

edit(E+'📤️promotion/🟦️.ts',
(''' /** 🔏️ The promotion serves a command that runs only an implementation sealed from the current live tree: it never joins a promotion in flight and never takes a snapshot that is not fresh against the live tree as served; it waits for the lock and promotes again when the tree drifted meanwhile. */
 readonly current?:boolean;''',''' /** ⏳️ The promotion is waited for: it waits for the lock as long as a command may, never leaves with a drifted snapshot, and reuses a stored one only when that one is witnessed as the current sources. A broken file or a torn spot is held as in any publication. */
 readonly wait?:boolean;
 /** 🔏️ Only the current sources will do: waits like `wait`, takes no proven bytes and refuses every held file, hole and move of the tree. */
 readonly exact?:boolean;'''),
(' await step("read-current");let current=usable();\n',' const strict=dependencies.wait===true||dependencies.exact===true;\n await step("read-current");let current=usable();\n'),
('if(current&&drift?.fresh&&(!dependencies.current||sealedExactSourceV1(','if(current&&drift?.fresh&&(!strict||sealedExactSourceV1('),
('demanding=dependencies.current===true||dependencies.stage===true,','demanding=strict||dependencies.stage===true,'),
('const adopts=(value:{receipt:SealedReceiptV1|undefined}|undefined)=>dependencies.current===true?','const adopts=(value:{receipt:SealedReceiptV1|undefined}|undefined)=>strict?'),
('dependencies.capture(signal,dependencies.current===true?undefined:provenBytes)','dependencies.capture(signal,dependencies.exact===true?undefined:provenBytes)'),
('if(dependencies.current===true&&((candidate.held?.length??0)>0','if(dependencies.exact===true&&((candidate.held?.length??0)>0'),
('if(dependencies.current===true&&tree===null)','if(dependencies.exact===true&&tree===null)'),
('if(dependencies.current===true)return block(refused,tree,true);','if(dependencies.exact===true)return block(refused,tree,true);'),
(''' /** 🕰️ A promote run: it publishes the proven `moment` also when the tree has moved since, without the witness of the current sources. Without a `moment` it has no effect. */
 readonly behind?:boolean;
 /** 🕰️ The digests of the files of the one moment the run proved (`🕰️moment`); a capture that holds anything else is refused. */''',
 ''' /** 🕰️ The one moment a publication that is not `exact` proved (`🕰️moment`): it is published also when the tree has moved since, without the witness of the current sources. Every file of a capture is the moment's, but those the publication holds at proven bytes; anything else is refused. */'''),
('const behind=dependencies.behind===true&&dependencies.moment!==undefined;','const behind=dependencies.exact!==true&&dependencies.moment!==undefined;'),
('const outside=behind?sealedOutsideMomentV1(workspace,dependencies.moment!,candidate.snapshot.files):undefined;',
 'const substituted=new Set([...(candidate.held??[]).map(file=>file.path),...(candidate.holes??[]).map(hole=>hole.path)]),outside=behind?sealedOutsideMomentV1(workspace,dependencies.moment!,candidate.snapshot.files.filter(file=>!substituted.has(file.path))):undefined;'),
('const exact=dependencies.current===true&&!!tree&&sealedTreeDriftV1(workspace,tree,policy,environment).fresh;','const still=(dependencies.exact===true||dependencies.wait===true)&&!!tree&&sealedTreeDriftV1(workspace,tree,policy,environment).fresh;'),
('if(behind&&!exact)say("newerWaits",{digest:shortDigest(digest)});','if(behind&&!still)say("newerWaits",{digest:shortDigest(digest)});'),
('if(dependencies.current===true&&!behind&&!exact){','if(!still&&!behind&&(dependencies.exact===true||dependencies.wait===true&&dependencies.generation===true)){'),
('const {exactSource:priorWitness,...unwitnessed}=baseReceipt;void priorWitness;const receipt:SealedReceiptV1={...unwitnessed,...exact?{exactSource:true as const}:{}};',
 'const {exactSource:priorWitness,...unwitnessed}=baseReceipt;void priorWitness;const whole=still&&(candidate.held?.length??0)===0&&(candidate.holes?.length??0)===0&&fallbackHeld.length===0;const receipt:SealedReceiptV1={...unwitnessed,...whole?{exactSource:true as const}:{}};'))

P=E+'🔁️promoter/🟦️.ts'
edit(P,('workspaceSources?:boolean;','workspaceSources?:boolean;wait?:boolean;') if False else ('isolatedStore?:string;current?:boolean;behind?:boolean;','isolatedStore?:string;wait?:boolean;exact?:boolean;'),
('...(options.current?{current:true}:{}),...(options.behind?{behind:true}:{}),','...(options.wait?{wait:true}:{}),...(options.exact?{exact:true}:{}),'),
('nxAuthorizerMemoFileV1(memo,workspace,entry,true))));}}});','nxAuthorizerMemoFileV1(memo,workspace,entry,true)))).catch(error=>{if(signal.aborted)throw error;});}}});'))

edit(E+'🚦️trampoline/🟦️.ts',
('export interface TrampolineDemandV1{readonly current?:true;readonly behind?:true;','export interface TrampolineDemandV1{readonly wait?:true;readonly exact?:true;'),
('...demand?.current===true?{current:true}:{},...demand?.behind===true?{behind:true}:{},','...demand?.wait===true?{wait:true}:{},...demand?.exact===true?{exact:true}:{},'),
('promote(root,path,admitted,say,true,generation,{current:true,signal,...held===undefined?{}:{behind:true as const,moment:held}})','promote(root,path,admitted,say,true,generation,{wait:true,signal,...held===undefined?{}:{moment:held}})'),
('demand:TrampolineDemandV1={signal,...currentCommand?{current:true as const}:{},','demand:TrampolineDemandV1={signal,...currentCommand?{wait:true as const,exact:true as const}:{},'))

X=E+'🪞️live-exact/🟦️.ts'
edit(X,
('if(!sealedExactSourceV1(input.root,receipt,policy,input.environment,session))return{exact:false,reason:"source",detail:entry};',
 'if(!sealedExactSourceV1(input.root,receipt,policy,input.environment,session)){const held=heldPathsV1(store.directory,pointer.digest);return{exact:false,reason:"source",detail:held.length?`${entry}: held back / zurückgehalten: ${held.join(", ")}`:entry};}'),
('''/** 🪞️ Proves, reading only,''','''/** 🕳️ The files the snapshot of a digest holds at their last proven bytes (`held.json` of its entry). */
function heldPathsV1(directory:string,digest:string):readonly string[]{
 try{const held=JSON.parse(readFileSync(join(directory,"held.json"),"utf8")) as {digest:string;rows:{path:string}[]};return held.digest===digest?held.rows.map(row=>row.path):[];}catch{return[];}
}

/** 🕳️ Why a whole publication is not the current sources. */
export type SealedGapV1=Readonly<{entry:string;why:"unpublished"|"receipt"|"held"|"moved";held:readonly string[]}>;

/** 🕳️ The first entry of a whole publication that is not witnessed as the current sources: without a pointer, without a readable receipt, holding files back, or published while the tree moved; `undefined` only when the door and every kernel are witnessed. No entry may be missing. */
export function sealedUnwitnessedV1(root:string,policy:SealedPolicyV1=sealedPolicyV1,entries=partitionEntryKeysV1()):SealedGapV1|undefined{
 for(const entry of[entries.door,...entries.kernels]){
  const store=sealedEntryOfV1(root,entry,policy),pointer=readSealedPointerV1(store);
  if(pointer===undefined)return{entry,why:"unpublished",held:[]};
  const receipt=readSealedReceiptV1(store,pointer.digest);
  if(receipt===undefined)return{entry,why:"receipt",held:[]};
  const held=heldPathsV1(store.directory,pointer.digest);
  if(receipt.exactSource!==true)return{entry,why:held.length?"held":"moved",held};
 }
 return undefined;
}

/** 🪞️ Proves, reading only,'''),
('import {readdirSync} from "node:fs";','import {readFileSync,readdirSync} from "node:fs";'))

W=C+'👷️worker/🟦️.ts'
edit(W,
('  if(ran.code===0&&ran.expired===null&&ran.failure===undefined)return{ready:true,detail:""};\n','''  if(ran.code===0&&ran.expired===null&&ran.failure===undefined){
   const gap=unwitnessed();
   if(gap===undefined)return{ready:true,detail:""};
   const said=(["en","de"] as const).map(language=>texts[language][gap.why].replace("{entry}",gap.entry).replace("{files}",gap.held.join(", "))).join(" / ");
   return{ready:false,fault:promotionFaultV1({output:said,code:1,expired:false,root,home:homedir()}),detail:said};
  }
'''),
('waitLimitMilliseconds:number=CHECKOUT_SERVES_POLICY_V1.promotionWaitLimitMilliseconds):CheckoutTestImplementationPortV1{','waitLimitMilliseconds:number=CHECKOUT_SERVES_POLICY_V1.promotionWaitLimitMilliseconds,unwitnessed:()=>SealedGapV1|undefined=()=>sealedUnwitnessedV1(root)):CheckoutTestImplementationPortV1{'),
('import {proveSealedLiveExactV1}','import {sealedUnwitnessedV1,type SealedGapV1} from "../../../../🏛️sealed/🪞️live-exact/🟦️.ts";\nimport {proveSealedLiveExactV1}'))
edit(C+'🍽️serves/🧬️schema/🔣️.json',
('"en": {"proof": "sealed proof','"en": {"unpublished": "{entry} is not published", "receipt": "the publication of {entry} has no receipt that can be read", "held": "the publication of {entry} holds files at their last proven bytes, so no test runs on it: {files}", "moved": "the publication of {entry} is not witnessed as the current sources", "proof": "sealed proof'),
('"de": {"proof": "Versiegelungsbeweis','"de": {"unpublished": "{entry} ist nicht veröffentlicht", "receipt": "die Veröffentlichung von {entry} hat keinen lesbaren Beleg", "held": "die Veröffentlichung von {entry} hält Dateien auf ihren zuletzt bewährten Bytes, daher läuft kein Test darauf: {files}", "moved": "die Veröffentlichung von {entry} ist nicht als aktueller Quellstand bezeugt", "proof": "Versiegelungsbeweis'))

# the laws that asked for the current sources ask for both words
CUR=r'resolveSealedImplementationV1|promoteLiveTreeV1'
for name,count in [('📤️promotion/🧪️tests/exact-source.test.ts',2),('🧪️tests/🛫️single-flight/🟦️.ts',4),('🧪️tests/⏱️bounded-wait/🟦️.ts',2),('🧪️tests/✅️verified-capture/🟦️.ts',4),('🪞️live-exact/🧪️tests/🔏️sealed/🟦️.ts',1)]:
    lines(E+name,CUR,'current:true','wait:true,exact:true',count)
lines(E+'🧪️tests/🧺️shared-generation/🟦️.ts',CUR,'current:true','wait:true,exact:true',1)
again(E+'🧪️tests/🧺️shared-generation/🟦️.ts','current:demand?.current,','wait:demand?.wait,exact:demand?.exact,',1)
lines(E+'🧪️tests/🚦️trampoline/🟦️.ts',r'demands\.push','demands.push(demand?.current)','demands.push(demand?.wait&&demand?.exact)',4)
again(E+'🧪️tests/🚦️trampoline/🟦️.ts','policy,current:true});','policy,wait:true,exact:true});',2)
edit(E+'🧪️tests/🧫️fixtures/📜️trampoline.ts',('demand?:{current?:boolean})','demand?:{wait?:boolean;exact?:boolean})'),('...demand?.current?{current:true}:{}','...demand?.wait?{wait:true}:{},...demand?.exact?{exact:true}:{}'))

Q=E+'🧪️tests/🕰️survives-an-edit/🟦️.ts'
edit(Q,('current:demand?.current,signal:demand?.signal,...demand as object','signal:demand?.signal,...demand as object'),('{...scene.options,current:true,step:','{...scene.options,wait:true,exact:true,step:'))

new(E+'🧪️tests/🧷️held-in-a-moment/🟦️.ts','''/** 🧷️ Contract: a publication of a moment that holds a broken file is the moment for every file but that one, which is its last proven bytes; `held.json` names it, and nothing witnesses the set as the current sources.
 * @see ../../📤️promotion/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{readFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{sealedUnwitnessedV1}from"../../🪞️live-exact/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const digest=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

test("a held file is the only file of a published moment that is not of it, and the store says which",async()=>{
 expect(sealedPolicyV1.cacheDirectory.length).toBeGreaterThan(0);
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),capture=fixtureCaptureV1(root),options={policy:testPolicyV1,loader:fixtureLoaderV1,capture,environment:{SEMIO_LANGUAGE:"en"}};
 await resolveSealedImplementationV1(root,entry,options);
 const proven=digest(readFileSync(join(root,"tool/helper.ts")));
 setFixtureTreeV1(root,"S");
 const data=readFileSync(join(root,"tool/data.json"));
 const moment={since:Date.now()+1,files:new Map((await capture(new AbortController().signal)).snapshot.files.map(file=>[file.path,digest(file.bytes())]))};
 const answer=await resolveSealedImplementationV1(root,entry,{...options,wait:true,moment});
 expect(["promoted","refreshed"]).toContain(answer.status);
 const pointer=readSealedPointerV1(entry)!,receipt=readSealedReceiptV1(entry,pointer.digest)!,rows=new Map(receipt.tree!.files.map(row=>[row[0],row[1]]));
 expect(receipt.exactSource).toBeUndefined();
 expect(rows.get("tool/helper.ts")).toBe(proven);
 expect(rows.get("tool/data.json")).toBe(digest(data));
 expect(JSON.parse(readFileSync(join(entry.directory,"held.json"),"utf8"))).toMatchObject({digest:pointer.digest,rows:[{path:"tool/helper.ts",proven}]});
 expect(sealedUnwitnessedV1(root,testPolicyV1,{door:fixtureEntryV1,kernels:[]})).toEqual({entry:fixtureEntryV1,why:"held",held:["tool/helper.ts"]});
},120_000);
''')

K=E+'🧪️tests/🤝️wait-exact/'
case={"trees":[{"name":"a clean change","tree":"B","hole":False},{"name":"a file that does not parse","tree":"S","hole":False},{"name":"a hole","tree":"B","hole":True},{"name":"a file that cannot be loaded","tree":"X","hole":False}],
 "asks":[{"name":"neither","wait":False,"exact":False},{"name":"wait","wait":True,"exact":False},{"name":"exact","wait":False,"exact":True},{"name":"wait and exact","wait":True,"exact":True}]}
new(K+'🔣️.json',dumps(case))
new(K+'🐍️.py','''"""🤝️ Independent Python oracle of `🔣️.json`: whether each asking publishes a tree and whether what it publishes is witnessed as the current sources. Usage: python3 -I 🐍️.py"""
import json,os
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
def outcome(tree,ask):
    loadable=tree["tree"]!="X";whole=tree["tree"]!="S" and not tree["hole"]
    published=loadable and (whole or not ask["exact"])
    return [published,published and whole and (ask["wait"] or ask["exact"])]
print(json.dumps([[outcome(tree,ask) for ask in F["asks"]] for tree in F["trees"]]))
''')
new(K+'🟦️.ts','''/** 🤝️ Contract: waiting for a publication and asking for the current sources are two words; a held file or a hole is published by the first and refused by the second, and never counts as current.
 * @see ../../📤️promotion/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{rmSync}from"node:fs";
import{join}from"node:path";
import{readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1,type SealedDepsV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("every asking publishes and witnesses every tree as the Python oracle says, and a held publication serves no command that asks for the current sources",async()=>{
 const got:[boolean,boolean][][]=[];
 for(const tree of fixture.trees){
  const row:[boolean,boolean][]=[];
  for(const ask of fixture.asks){
   const root=makeFixtureWorkspaceV1("A");roots.push(root);
   const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),capture=fixtureCaptureV1(root),options={policy:testPolicyV1,loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}};
   const holed:SealedDepsV1["capture"]=async(signal,proven)=>{const found=await capture(signal,proven);return tree.hole?{...found,holes:[{path:"tool/helper.ts",importer:null,reason:"proven-bytes-for-torn-file"} as never]}:found;};
   await resolveSealedImplementationV1(root,entry,{...options,capture});
   setFixtureTreeV1(root,tree.tree);
   const answer=await resolveSealedImplementationV1(root,entry,{...options,capture:holed,wait:ask.wait,exact:ask.exact});
   const published=answer.status==="promoted"||answer.status==="refreshed",pointer=readSealedPointerV1(entry)!;
   row.push([published,published&&readSealedReceiptV1(entry,pointer.digest)?.exactSource===true]);
   if(published&&tree.tree==="S"){
    const strict=await resolveSealedImplementationV1(root,entry,{...options,capture,wait:true,exact:true});
    expect(strict.status,`${tree.name} after ${ask.name}`).toBe("blocked");
   }
  }
  got.push(row);
 }
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(got);
},120_000);
''')
T_=C+'🧪️tests/🟦️.ts'
b=read(T_);t=b.decode();n=0;out=[]
for line in t.split('\n'):
    if 'promoteImplementationV1(directory,script,' in line:
        for old,fill in [(',()=>{}),',',()=>{},undefined,undefined,()=>undefined),'),(',()=>{});',',()=>{},undefined,undefined,()=>undefined);'),(',line=>lines.push(line));',',line=>lines.push(line),undefined,undefined,()=>undefined);')]:
            if old in line:line=line.replace(old,fill,1);n+=1;break
    out.append(line)
if n!=4:stop(T_,f"{n} of 4 calls of promoteImplementationV1 with a script")
save(T_,b,'\n'.join(out))

new(E+'🧪️tests/🕳️unwitnessed/🔣️.json',dumps({"entries":[
 {"name":"nothing published","state":"none","why":"unpublished"},{"name":"a damaged receipt","state":"damaged","why":"receipt"},{"name":"a missing receipt","state":"removed","why":"receipt"},
 {"name":"a plain publication","state":"plain","why":"moved"},{"name":"a held file","state":"held","why":"held"},{"name":"the current sources","state":"exact","why":None}]}))
new(E+'🧪️tests/🕳️unwitnessed/🐍️.py','''\"\"\"🕳️ Independent Python oracle of `🔣️.json`: why a store after a publication is not the current sources. Usage: python3 -I 🐍️.py\"\"\"
import json,os
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
WHY={"none":"unpublished","damaged":"receipt","removed":"receipt","plain":"moved","held":"held","exact":None}
print(json.dumps([WHY[row["state"]] for row in F["entries"]]))
''')
new(E+'🧪️tests/🕳️unwitnessed/🟦️.ts','''/** 🕳️ Contract: after a publication that ended with 0, anything but a witnessed snapshot of every entry is a gap.
 * @see ../../🪞️live-exact/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{sealedUnwitnessedV1}from"../../🪞️live-exact/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the gap after a publication is that of the Python oracle",async()=>{
 const got:(string|null)[]=[];
 for(const row of fixture.entries){
  const root=makeFixtureWorkspaceV1("A");roots.push(root);
  const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),options={policy:testPolicyV1,loader:fixtureLoaderV1,capture:fixtureCaptureV1(root),environment:{SEMIO_LANGUAGE:"en"}};
  if(row.state!=="none")await resolveSealedImplementationV1(root,entry,{...options,...row.state==="plain"?{}:{wait:true}});
  if(row.state==="held"){setFixtureTreeV1(root,"S");await resolveSealedImplementationV1(root,entry,{...options,wait:true});}
  const receipt=row.state==="none"?"":entry.receipt(readSealedPointerV1(entry)!.digest);
  if(row.state==="damaged"){chmodSync(receipt,0o644);writeFileSync(receipt,"{");}
  if(row.state==="removed")rmSync(receipt,{force:true});
  got.push(sealedUnwitnessedV1(root,testPolicyV1,{door:fixtureEntryV1,kernels:[]})?.why??null);
 }
 expect(got).toEqual(fixture.entries.map(row=>row.why));
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(got);
},120_000);
''')

new(E+'🧪️tests/🌀️moving-tree/🔣️.json',dumps({"publications":5,"moves":[
 {"name":"an edit of the same imports during every capture is read again","when":"capture","imports":False,"captures":5,"published":5,"witnessed":5},
 {"name":"new imports during every capture","when":"capture","imports":True,"captures":20,"published":0,"witnessed":0},
 {"name":"an edit after the capture","when":"validate","imports":False,"captures":5,"published":5,"witnessed":0}]}))
new(E+'🧪️tests/🌀️moving-tree/🐍️.py','''\"\"\"🌀️ Independent Python oracle of `🔣️.json`: captures per publication of a tree that keeps moving (an edit that keeps the imports is read again; new imports are captured again until the count of moving files stops falling). Usage: python3 -I 🐍️.py\"\"\"
import json,os
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
ATTEMPTS=3
def publication(move):
    if move["when"]=="capture" and move["imports"]:
        captures,best,stalls,moving=0,None,0,1
        while True:
            captures+=1
            if best is None or moving<best: best,stalls=moving,0
            else:
                stalls+=1
                if stalls>=ATTEMPTS: return captures,False
    return 1,True
rows=[]
for move in F["moves"]:
    captures,published=publication(move);count=F["publications"] if published else 0;rows.append([captures*F["publications"],count,count if move["when"]=="capture" else 0])
print(json.dumps(rows))
''')
new(E+'🧪️tests/🌀️moving-tree/🟦️.ts','''/** 🌀️ Contract: what five publications in a row of a tree that keeps moving cost and leave: none is witnessed as current.
 * @see ../../📤️promotion/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1,type SealedDepsV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("a moving tree costs the captures of the Python oracle and is never witnessed",async()=>{
 expect(testPolicyV1.captureAttempts).toBe(3);
 const got:[number,number,number][]=[];
 for(const move of fixture.moves){
  const root=makeFixtureWorkspaceV1("A");roots.push(root);
  const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),capture=fixtureCaptureV1(root),options={policy:testPolicyV1,loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}};
  await resolveSealedImplementationV1(root,entry,{...options,capture});
  let edit=0,captures=0,published=0,witnessed=0;
  const write=():void=>{edit++;const extra=move.imports?`import"./extra-${edit}.json"with{type:"json"};`:"";if(move.imports)writeFileSync(join(root,`tool/extra-${edit}.json`),'{"n":1}');writeFileSync(join(root,"tool/helper.ts"),`${extra}export const v="${edit}";`);};
  const moving:SealedDepsV1["capture"]=async(signal,proven)=>{captures++;const found=await capture(signal,proven);if(move.when==="capture")write();return found;};
  for(let round=0;round<fixture.publications;round++){
   write();
   const answer=await resolveSealedImplementationV1(root,entry,{...options,capture:moving,wait:true,step:name=>{if(move.when==="validate"&&name==="validate")write();}});
   if(answer.status==="promoted"||answer.status==="refreshed"){published++;if(readSealedReceiptV1(entry,readSealedPointerV1(entry)!.digest)?.exactSource===true)witnessed++;}
  }
  got.push([captures,published,witnessed]);
 }
 expect(got).toEqual(fixture.moves.map(move=>[move.captures,move.published,move.witnessed]));
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(got);
},120_000);
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"Publishing holds a broken file at its proven bytes","after":[SURVIVE],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')

import{capturedLoaderPrefixV1}from"../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
/** 🗂️ Contract: the sealed store keeps a half-finished edit of the live tree away from every command. A snapshot is promoted only after every file parses and the candidate boots in a loader; a failure names the file in English and German and the last good snapshot keeps running; the same broken tree is never captured twice; a touched but unchanged tree is not drift; an older snapshot returns without a second validation; garbage collection keeps the current snapshot and the declared previous ones. The digest of a stored snapshot is the one the loader checks, and the stored text runs in the real loader. */
import{afterAll,expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{existsSync,mkdirSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{fileURLToPath}from"node:url";
import{join,dirname,relative}from"node:path";
import Ajv from"ajv";
import ts from"typescript";
import{validateJsonSchemaSubset}from"../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{buildSourceClosureIdentityV1,buildSourceClosureStreamLoaderV1}from"../../../📥️source/🔏️closure/🟦️.ts";
import policyData from"../../🔣️.json";
import schema from"../../🧬️schema/🔣️.json";
import{implementationModeV1,retireOrphanedSealedEntriesV1,sealedStoreDirectoryV1,type ImplementationModeV1,readSealedBlockedV1,readSealedPointerV1,readSealedReceiptV1,readSealedSnapshotV1,sealedBlockedOfV1,sealedEntryOfV1,sealedLanguagesV1,sealedPointerOfV1,sealedReceiptOfV1,sealedTextV1,sealedTreeDriftV1,sealedTreeOfCaptureV1,sealedChangesV1,type SealedPolicyV1}from"../../🟦️.ts";
import{collectNamedContentsV1,collectSealedStoreV1,resolveSealedImplementationV1,sealedStaleStampV1,syntaxRowsOfSnapshotV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,labelOfTextV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import inheritedPin from"../🧫️fixtures/🪪️inherited-pin.json";
import syntaxCorpus from"../🔬️syntax/🔣️.json";
import ledger from"../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const world=(label="A",policy:SealedPolicyV1=testPolicyV1,base?:string)=>{
 const root=makeFixtureWorkspaceV1(label,base);roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1,policy),count={captures:0,loads:0},capture=fixtureCaptureV1(root,fixtureEntryV1,()=>{count.captures++;}),notices:string[]=[];
 const run=(extra:Record<string,unknown>={})=>resolveSealedImplementationV1(root,entry,{capture,loader:fixtureLoaderV1,policy,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:text=>notices.push(text),...extra});
 return{root,entry,count,notices,run,policy};
};
const ajv=new Ajv({strict:false}),definition=(name:string)=>ajv.compile({$ref:"#/definitions/"+name,definitions:schema.definitions} as object);

test("the policy is closed and bilingual with the same placeholders",()=>{
 const validate=new Ajv({strict:true,allErrors:true}).compile(schema);
 expect(validate(policyData),JSON.stringify(validate.errors)).toBe(true);
 expect(validateJsonSchemaSubset(schema,policyData)).toEqual([]);
 const mutate=(change:(copy:any)=>void)=>{const copy=structuredClone(policyData);change(copy);return copy;};
 for(const bad of[mutate(copy=>{copy.extra=1;}),mutate(copy=>{delete copy.texts.blocked.de;}),mutate(copy=>{copy.defaultMode="maybe";}),mutate(copy=>{copy.keepPrevious=99;}),mutate(copy=>{copy.cacheDirectory="/absolute";})])expect(validate(bad)).toBe(false);
 const placeholders=(value:string)=>[...value.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]).sort().join(",");
 const walk=(table:any,path:string):void=>{if(typeof table.en==="string"){expect(placeholders(table.en),path).toBe(placeholders(table.de));return;}for(const[key,value] of Object.entries(table))walk(value,path+"."+key);};
 walk(policyData.texts,"texts");
  expect(policyData.defaultMode).toBe("sealed");expect(policyData.modes).toEqual(["sealed","promote"]);
});

test("a peer's syntax error in a file with proven bytes is held back at the original location and the rest is staged",async()=>{
 const w=world(),load=async()=>({ok:true as const,milliseconds:1});
 await w.run({load});const before=readSealedPointerV1(w.entry)!.digest;
 setFixtureTreeV1(w.root,"S");writeFileSync(join(w.root,"tool/data.json"),'{"x":2}');w.notices.length=0;
 const staged=await w.run({stage:true,load});
 expect(staged.status).toBe("staged");expect(readSealedPointerV1(w.entry)!.digest).toBe(before);
 expect(labelOfTextV1(staged.text)).toBe("A");
 expect(w.notices.join(""),"original syntax location is actionable").toMatch(/tool\/helper\.ts:\d+:\d+ /u);
 expect(w.notices.join("")).toContain("held back");
 const held=JSON.parse(readFileSync(join(w.entry.directory,"held.json"),"utf8")) as{digest:string;rows:{path:string;live:string;proven:string}[]};
 expect(held.digest).toBe(staged.pointer.digest);expect(held.rows.map(row=>row.path)).toEqual(["tool/helper.ts"]);
 expect(held.rows[0]!.live).not.toBe(held.rows[0]!.proven);
});

test("held-back missing export emits the original validation location without moving the pointer",async()=>{
 const w=world(),load=async()=>({ok:true as const,milliseconds:1});
 await w.run({load});const before=readSealedPointerV1(w.entry)!.digest;
 writeFileSync(join(w.root,"tool/helper.ts"),'export const w="S";');writeFileSync(join(w.root,"tool/data.json"),'{"x":2}');w.notices.length=0;
 const staged=await w.run({stage:true,load});
 expect(staged.status).toBe("staged");expect(readSealedPointerV1(w.entry)!.digest).toBe(before);
 expect(w.notices.join(""),"original validation refusal is actionable").toMatch(/tool\/entry\.ts:\d+:\d+ /u);
 expect(w.notices.join("")).toContain("held back");
});

test("the mode switch reads the declared variable, has no live mode and refuses an unknown value (live included) in both languages",()=>{
 expect(implementationModeV1({})).toBe(policyData.defaultMode as ImplementationModeV1);
 expect(implementationModeV1({[policyData.modeVariable]:"promote"})).toBe("promote");
 expect(()=>implementationModeV1({[policyData.modeVariable]:"live"})).toThrow(/Expected SEMIO_REPO_SEAL=sealed\|promote[\s\S]*Erwartet SEMIO_REPO_SEAL=sealed\|promote/u);
 expect(implementationModeV1({[policyData.modeVariable]:"SEALED"})).toBe("sealed");
 expect(()=>implementationModeV1({[policyData.modeVariable]:"fast"})).toThrow(/Expected SEMIO_REPO_SEAL=sealed\|promote[\s\S]*Erwartet SEMIO_REPO_SEAL=sealed\|promote/u);
 expect(()=>implementationModeV1({[policyData.modeVariable]:"fast",SEMIO_LANGUAGE:"de"})).toThrow(/^Erwartet/u);
 expect(sealedLanguagesV1({LANG:"de_CH.UTF-8"})).toEqual(["de"]);
 expect(sealedLanguagesV1({})).toEqual(["en","de"]);
 expect(()=>sealedTextV1(["en"],"blocked",{})).toThrow(/placeholder/u);
});

test("a cold promotion publishes snapshot, receipt and pointer; the digest is the loader's; the stored text runs in the real loader; the next command captures nothing",async()=>{
 const w=world();
 const first=await w.run();
 expect(first.status).toBe("promoted");expect(w.count.captures).toBe(1);
 const pointer=readSealedPointerV1(w.entry)!,receipt=readSealedReceiptV1(w.entry,pointer.digest)!;
 expect(first.pointer.digest).toBe(pointer.digest);
 expect(pointer.digest).toBe(buildSourceClosureIdentityV1(JSON.parse(first.text)));
 expect(receipt.validation.loadMilliseconds).not.toBeNull();expect(receipt.changes).toEqual({previous:null,added:4,removed:0,changed:0,paths:["package.json","tool/data.json","tool/entry.ts","tool/helper.ts"]});
 expect(definition("Pointer")(pointer)).toBe(true);expect(definition("Receipt")(receipt)).toBe(true);expect(sealedPointerOfV1(pointer)).toBeDefined();expect(sealedReceiptOfV1(receipt)).toBeDefined();
 expect(readSealedSnapshotV1(w.entry,pointer)).toBe(first.text);
 expect(readFileSync(w.entry.pointer,"utf8")).toBe(JSON.stringify(pointer));
 const second=await w.run();
 expect(second.status).toBe("fresh");expect(w.count.captures).toBe(1);expect(second.text).toBe(first.text);
 const out=await new Promise<string>(accept=>{const child=spawn(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),pointer.digest,"x","y"],{stdio:["ignore","pipe","pipe","pipe"],env:{...process.env,[contentsVariableV1]:w.entry.store,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});let output="";child.stdout!.on("data",data=>output+=data);child.stderr!.on("data",data=>output+=data);child.on("close",()=>accept(output));(child.stdio[3] as NodeJS.WritableStream).end(second.text);});
 expect(out).toBe("RAN A 1 x,y\n");
});

test("an edit is promoted, a touch is not drift, and the promotion records what changed",async()=>{
 const w=world();await w.run();
 const touched=new Date(Date.now()+5000);utimesSync(join(w.root,"tool/helper.ts"),touched,touched);
 expect((await w.run()).status).toBe("fresh");expect(w.count.captures).toBe(1);
 setFixtureTreeV1(w.root,"B");
 const next=await w.run();
 expect(next.status).toBe("promoted");expect(w.count.captures).toBe(2);expect(labelOfTextV1(next.text)).toBe("B");
 const receipt=readSealedReceiptV1(w.entry,next.pointer.digest)!;
 expect(receipt.changes).toMatchObject({added:0,removed:0,changed:1,paths:["tool/helper.ts"]});
 expect(next.pointer.previous).toHaveLength(1);
 const log=readFileSync(join(w.entry.directory,"promotions.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(log).toHaveLength(2);expect(log[1]).toMatchObject({digest:next.pointer.digest,previous:log[0].digest,changed:1});
 expect(sealedChangesV1({digest:"a".repeat(64),files:[["a","1"],["b","2"]]},[["b","3"],["c","4"]])).toMatchObject({added:1,removed:1,changed:1});
 const tree=receipt.tree!;
 expect(sealedTreeDriftV1(w.root,tree).fresh).toBe(true);
 writeFileSync(join(w.root,"tool/extra.json"),"{}");
 expect(sealedTreeDriftV1(w.root,tree).fresh).toBe(true);
 writeFileSync(join(w.root,"tool/helper.ts"),'export const v="Z";');
 expect(sealedTreeDriftV1(w.root,tree)).toEqual({fresh:false,changed:["tool/helper.ts"]});
});

test("a load failure keeps the last good snapshot, names the file in English and German, and the same tree is not captured again; the fix is promoted and clears the record",async()=>{
 const w=world();const good=await w.run();
 setFixtureTreeV1(w.root,"X");
 const blocked=await w.run();
 expect(blocked.status).toBe("blocked");expect(blocked.text).toBe(good.text);expect(blocked.pointer.digest).toBe(good.pointer.digest);
 expect(blocked.rows[0]).toMatchObject({path:"tool/helper.ts"});
 const printed=w.notices.join("");
 expect(printed).toContain("The live tree is not promoted: tool/helper.ts");expect(printed).toContain("Der Arbeitsbaum wird nicht befördert: tool/helper.ts");
 expect(printed).not.toContain("=live");
 const record=readSealedBlockedV1(w.entry)!;expect(definition("Blocked")(record)).toBe(true);expect(sealedBlockedOfV1(record)).toBeDefined();
 const before=w.count.captures;
 expect((await w.run()).status).toBe("blocked");expect(w.count.captures).toBe(before);
 setFixtureTreeV1(w.root,"C");
 const fixed=await w.run();
 expect(fixed.status).toBe("promoted");expect(labelOfTextV1(fixed.text)).toBe("C");expect(readSealedBlockedV1(w.entry)).toBeUndefined();
});

test("a new file that does not parse has no proven bytes, so the capture's failure is the refusal; without any good snapshot every unparsable file is",async()=>{
 const w=world();const good=await w.run();
 writeFileSync(join(w.root,"tool/helper.ts"),'import"./extra.ts";export const v="A";');writeFileSync(join(w.root,"tool/extra.ts"),"export const q=;");
 const blocked=await w.run();
 expect(blocked.status).toBe("blocked");expect(blocked.text).toBe(good.text);expect(blocked.rows[0]!.message).toContain("Unexpected ;");
 expect(w.notices.join("")).toContain("Unexpected ;");
 const cold=world("S");
 await expect(cold.run()).rejects.toMatchObject({code:"SEMIO_IMPLEMENTATION_NONE",message:expect.stringMatching(/No sealed snapshot exists yet[\s\S]*Es gibt noch keinen versiegelten Schnappschuss/u)});
 const german=world("S");
 await expect(german.run({environment:{SEMIO_LANGUAGE:"de"}})).rejects.toThrow(/^\[implementation\] Es gibt noch keinen/u);
});

test("an older digest returns without a second validation, and collection keeps the current and the declared previous snapshots",async()=>{
 const policy:SealedPolicyV1={...testPolicyV1,keepPrevious:1,quietMilliseconds:0};
 const w=world("A",policy);const seen:string[]=[];
 const run=async(label:string)=>{setFixtureTreeV1(w.root,label);const loads=w.count.loads;const result=await w.run({load:async()=>{w.count.loads++;return{ok:true as const,milliseconds:1};}});seen.push(result.pointer.digest);return{result,validated:w.count.loads-loads};};
 expect((await run("A")).validated).toBe(1);
 expect((await run("B")).validated).toBe(1);
 const back=await run("A");
 expect(back.result.status).toBe("promoted");expect(back.validated).toBe(0);expect(back.result.pointer.digest).toBe(seen[0]!);
 await run("C");await run("B");
 const files=readdirSync(w.entry.directory).filter(name=>/^[0-9a-f]{64}\.(seal\.)?json$/u.test(name));
 const pointer=readSealedPointerV1(w.entry)!;
 expect(new Set(files.map(name=>name.slice(0,64)))).toEqual(new Set([pointer.digest,...pointer.previous]));
 expect(pointer.previous).toHaveLength(1);
 expect(collectSealedStoreV1(w.root,w.entry,pointer,Date.now(),policy).removed).toBe(0);
 const tight:SealedPolicyV1={...policy,maximumBytes:1};
 expect(tight.maximumBytes).toBe(1);
});

test("a promotion writes each content once; the collection takes the contents only a superseded snapshot named, never one a kept snapshot or a live lease names, and never a fresh one",async()=>{
 const policy:SealedPolicyV1={...testPolicyV1,keepPrevious:0,quietMilliseconds:600_000},quiet:SealedPolicyV1={...policy,quietMilliseconds:0};
 const w=world("A",policy),store=new ContentStoreV1(w.entry.store),contentsOf=(digest:string)=>new Set(manifestContentsV1(readFileSync(w.entry.snapshot(digest),"utf8")));
 await w.run();const first=readSealedPointerV1(w.entry)!;
 const stored=store.list().length;expect(stored).toBe(contentsOf(first.digest).size);
 setFixtureTreeV1(w.root,"B");await w.run();const second=readSealedPointerV1(w.entry)!;
 const only=[...contentsOf(first.digest)].filter(sha=>!contentsOf(second.digest).has(sha));
 expect(only).toHaveLength(1);expect(store.list().length).toBe(stored+1);
 const later=Date.now()+120_000;
 expect(collectNamedContentsV1(w.entry.store,later,policy).removed).toBe(0);
 rmSync(join(w.entry.store,"contents","collected.json"),{force:true});
 const old=new Date(Date.now()-3_600_000);utimesSync(join(w.entry.store,"contents",only[0]!.slice(0,2),only[0]!),old,old);
 const release=leaseContentsV1(store,only,Date.now());
 expect(collectNamedContentsV1(w.entry.store,later,quiet).removed).toBe(0);expect(store.has(only[0]!)).toBe(true);
 release();expect(store.has(only[0]!)).toBe(true);
 rmSync(join(w.entry.store,"contents","collected.json"),{force:true});
 collectSealedStoreV1(w.root,w.entry,second,later,quiet);
 expect(existsSync(w.entry.snapshot(first.digest))).toBe(false);expect(store.has(only[0]!)).toBe(false);expect(new Set(store.list())).toEqual(contentsOf(second.digest));
});

test("a tree that changes while it is captured is read again where it moved and the stable result is promoted after one capture",async()=>{
 const w=world();const good=await w.run();
 let calls=0;const base=fixtureCaptureV1(w.root);
 setFixtureTreeV1(w.root,"B");
 const moving=async(signal:AbortSignal)=>{const candidate=await base(signal);calls++;if(calls===1)setFixtureTreeV1(w.root,"C");return candidate;};
 const settled=await w.run({capture:moving});
 expect(settled.status).toBe("promoted");expect(calls).toBe(1);expect(labelOfTextV1(settled.text)).toBe("C");expect(good.pointer.digest).not.toBe(settled.pointer.digest);
});

test("a waiting promoter can be cancelled, and the transpiler agrees with the independent TypeScript parser on the syntax corpus",async()=>{
 const w=world();await w.run();setFixtureTreeV1(w.root,"B");
 const abort=new AbortController();
 const holder=w.run({step:async(name:string)=>{if(name==="capture")await new Promise(accept=>setTimeout(accept,300));}});
 await new Promise(accept=>setTimeout(accept,60));
 const waiter=w.run({signal:abort.signal,policy:{...w.policy,promotion:{...w.policy.promotion,agedMilliseconds:0}}});setTimeout(()=>abort.abort(new Error("stopped")),80);
 await expect(waiter).rejects.toThrow("stopped");
 expect((await holder).status).toBe("promoted");
 for(const item of syntaxCorpus.cases){
  const mine=syntaxRowsOfSnapshotV1([{path:item.path,bytes:()=>Buffer.from(item.source)}]);
  const theirs=ts.transpileModule(item.source,{fileName:item.path,reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.Preserve}}).diagnostics??[];
  expect(mine.length===0,item.id+" "+JSON.stringify(mine)).toBe(item.valid);
  expect(theirs.length===0,item.id+" typescript").toBe(item.valid);
 }
 expect(existsSync(w.entry.directory)).toBe(true);
},60_000);

test("a handcrafted captured program retains its code while descriptor reads see live drift and naive reads stay blind",async()=>{
 let checkout=dirname(fileURLToPath(import.meta.url));while(!existsSync(join(checkout,"nx.json"))){const parent=dirname(checkout);if(parent===checkout)throw Error("Actual repository root required");checkout=parent;}
 for(const naive of[false,true]){
  const w=world("A",testPolicyV1,join(checkout,".cache","test-sandbox")),entry=join(w.root,"tool/drift.ts"),helper=join(w.root,"tool/helper.ts"),treeFile=join(w.root,"tree.json"),core=relative(join(w.root,"tool"),fileURLToPath(new URL("../../🟦️.ts",import.meta.url))).replaceAll("\\","/");
  const program='import{readFileSync}from"node:fs";import{createHash}from"node:crypto";import{relative,join}from"node:path";import{v}from"./helper.ts";import{sealedTreeDriftV1}from'+JSON.stringify(core)+';export async function runCapturedBuildSourceV1(args:string[]){const root=args[0]!,tree=JSON.parse(readFileSync(args[1]!,"utf8")),path=args[2]!,naive=args[3]==="true";const row=tree.files.find((item:string[])=>item[0]===path),fresh=naive?createHash("sha256").update(readFileSync(join(root,path))).digest("hex")===row[1]:undefined,result=naive?{fresh,changed:fresh?[]:[path]}:sealedTreeDriftV1(root,tree);console.log(JSON.stringify({...result,changed:result.changed.map((item:string)=>relative(args[4]!,join(root,item)).replaceAll("\\\\","/")),captured:v}));}';
  writeFileSync(entry,program);writeFileSync(treeFile,"{}");
  const candidate=await fixtureCaptureV1(checkout,relative(checkout,entry).replaceAll("\\","/"),undefined,join(w.root,".memo.json"))(new AbortController().signal),contentsStore=new ContentStoreV1(w.root),stored=candidate.snapshot.files.map(file=>{contentsStore.put(file.sha256,file.bytes());return file;}),manifest={...candidate.snapshot,files:stored.map(({path,sha256,size,imports})=>({path,sha256,size,imports}))},text=manifestTextV1(manifest),digest=buildSourceClosureIdentityV1(manifest),tree=sealedTreeOfCaptureV1(checkout,candidate.snapshot.files,candidate.structure)!;writeFileSync(treeFile,JSON.stringify(tree));
  const inside=()=>new Promise<unknown>((accept,reject)=>{const child=spawn(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),digest,checkout,treeFile,relative(checkout,helper).replaceAll("\\","/"),String(naive),w.root],{stdio:["ignore","pipe","pipe","pipe"],env:{...process.env,[contentsVariableV1]:w.root,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});let out="";child.stdout!.on("data",data=>out+=data);child.stderr!.on("data",data=>out+=data);child.on("error",reject);child.on("close",code=>{if(code!==0){reject(Error(out));return;}try{accept(JSON.parse(out.trim().split("\n").pop()!));}catch(error){reject(error);}});(child.stdio[3]as NodeJS.WritableStream).end(text);});
  expect(await inside()).toEqual({fresh:true,changed:[],captured:"A"});setFixtureTreeV1(w.root,"B");expect(await inside()).toEqual(naive?{fresh:true,changed:[],captured:"A"}:{fresh:false,changed:["tool/helper.ts"],captured:"A"});expect(sealedTreeDriftV1(checkout,tree).changed).toContain(relative(checkout,helper).replaceAll("\\","/"));
 }
},120_000);

test("the store is a declared ledger area with the policy's budget, and collection keeps what a pointer needs while it enforces the budget oldest first across entries",()=>{
 const area=ledger.areas.find(row=>row.id==="implementation")!;
 expect(area).toMatchObject({root:"repository",kind:"tree",directory:policyData.cacheDirectory.split("/").at(-1),budget:{bytes:policyData.maximumBytes}});
 expect(ledger.roots.repository.directory+"/"+area.directory).toBe(policyData.cacheDirectory);
 const w=world("A");const store=join(w.root,...policyData.cacheDirectory.split("/"));
 const make=(entryKey:string,digests:string[],current:string)=>{
  const directory=join(store,entryKey);mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,entry:"e/"+entryKey,digest:current,loader:"b".repeat(64),bytes:10,files:1,promotedAtMs:1,previous:[]}));
  digests.forEach((digest,index)=>{const path=join(directory,digest+".json");writeFileSync(path,"x".repeat(1000));const at=new Date(Date.now()-(100-index)*60_000);utimesSync(path,at,at);});
  return directory;
 };
 const hex=(character:string)=>character.repeat(64),first=make("aaaa",[hex("1"),hex("2"),hex("3")],hex("3")),second=make("bbbb",[hex("4"),hex("5")],hex("5"));
 const policy:SealedPolicyV1={...testPolicyV1,quietMilliseconds:60_000,maximumBytes:3000},entry=sealedEntryOfV1(w.root,"e/aaaa",policy);
 const pointer={version:1 as const,entry:"e/aaaa",digest:hex("3"),loader:"b".repeat(64),bytes:10,files:1,promotedAtMs:1,previous:[]};
 const removed=collectSealedStoreV1(w.root,{...entry,directory:first,pointer:join(first,"current.json")},pointer,Date.now(),policy);
 expect(removed.removed).toBeGreaterThan(0);
 const left=(directory:string)=>readdirSync(directory).filter(name=>/^[0-9a-f]{64}\.json$/u.test(name)).map(name=>name[0]).sort();
 expect(left(first)).toContain("3");expect(left(second)).toContain("5");
 expect(left(first).length+left(second).length).toBeLessThan(5);
});

test("a first promotion with no sealed snapshot succeeds although the promoting process inherited a partition pin and door digest of another store",async()=>{
 const w=world("A"),law=inheritedPin;
 expect(existsSync(w.entry.pointer)).toBe(false);
 const outcome=await w.run({environment:{...law.inherited,SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined}});
 expect<string>(outcome.status).toBe(law.status);expect(readSealedPointerV1(w.entry)?.digest).toBe(outcome.pointer.digest);
},60_000);

test("a candidate that loads but cannot do what the declared self-check commands do is not promoted, and the failure names the command and the place",async()=>{
 const w=world();const good=await w.run();
 setFixtureTreeV1(w.root,"R");
 const blocked=await w.run();
 expect(blocked.status).toBe("blocked");expect(blocked.pointer.digest).toBe(good.pointer.digest);
 expect(blocked.rows[0]!.message).toContain("repo leases status ended with status");expect(blocked.rows[0]!.message).toContain("self-check runtime failure");
 expect(w.notices.join("")).toContain("The live tree is not promoted");expect(w.notices.join("")).toContain("Der Arbeitsbaum wird nicht befördert");
 setFixtureTreeV1(w.root,"B");
 expect((await w.run()).status).toBe("promoted");
},60_000);

test("a self-check command that does not end within its budget (a loaded host) is a transient refusal that never stays blocked, unlike a command that fails",async()=>{
 const quick={...testPolicyV1,check:{...testPolicyV1.check,commandMilliseconds:700,ceilingMilliseconds:8000}} as typeof testPolicyV1;
 const w=world("A",quick);const good=await w.run();
 setFixtureTreeV1(w.root,"H");
 const slow=await w.run();
 expect(slow.status).toBe("blocked");expect(slow.pointer.digest).toBe(good.pointer.digest);
 expect(slow.rows[0]!.message).toContain("did not end");
 expect(readSealedBlockedV1(w.entry)?.transient,"a timeout is retried, not remembered").toBe(true);
 setFixtureTreeV1(w.root,"R");
 expect((await w.run()).status).toBe("blocked");
 expect(readSealedBlockedV1(w.entry)?.transient,"a failing command is a real refusal of this tree").toBe(false);
},120_000);

test("promoters coalesce: a follower of a live leader outlasts the short wait and gets the lock once the leader is done, a leftover record of a dead process makes it give up after the short wait, and the leader leaves no record behind",async()=>{
 const{withPromotionLockV1}=await import("../../📤️promotion/🟦️.ts");
 const policy={...testPolicyV1,lock:{pollMilliseconds:5,busyTimeoutMilliseconds:5,followerMaximumMilliseconds:300,currentMaximumMilliseconds:20_000,leaderMaximumMilliseconds:20_000}};
 const w=world();const entry=w.entry;const pause=(ms:number)=>new Promise<void>(done=>setTimeout(done,ms));
 const options=(served=()=>false,demanding=true)=>({policy,signal:new AbortController().signal,sleep:(ms:number)=>pause(ms),now:Date.now,step:()=>{},served,waiting:()=>{},demanding});
 const holder=join(entry.directory,"holder.json");
 let order:string[]=[];
 const leader=withPromotionLockV1(entry,options(),async()=>{order.push("leader-start");expect(JSON.parse(readFileSync(holder,"utf8")).pid).toBe(process.pid);await pause(1000);order.push("leader-end");return"L";});
 await pause(100);
 const follower=await withPromotionLockV1(entry,options(),async()=>{order.push("follower");return"F";});
 expect(await leader).toBe("L");expect(follower,"a demanding follower outlasts the 300 ms bound of a live leader").toBe("F");expect(order).toEqual(["leader-start","leader-end","follower"]);
 expect(existsSync(holder),"no record after the last holder").toBe(false);
 order=[];
 const{Database}=await import("bun:sqlite");
 const raw=new Database(entry.lock);raw.exec("BEGIN EXCLUSIVE");writeFileSync(holder,JSON.stringify({pid:2147483646,startedAtMs:Date.now()}));
 try{
  const started=Date.now();
  expect(await withPromotionLockV1(entry,options(),async()=>"never"),"a dead leader is no leader").toBeUndefined();
  expect(Date.now()-started).toBeLessThan(5000);
  expect(await withPromotionLockV1(entry,options(()=>true),async()=>"never"),"a served follower leaves at once").toBeUndefined();
 }finally{raw.exec("ROLLBACK");raw.close();}
},60_000);

import{Database as LightModelDatabaseV1}from"bun:sqlite";
import{readSealedCheckedV1,sealedChangedAtV1,sealedCheckedOfV1,sealedExplicitActionV1,sealedLightActionV1,writeSealedCheckedV1}from"../../🟦️.ts";

test("what a light command does with a snapshot equals the verdict of an independent SQL model over the whole grid, and it looks at the tree only when it must",()=>{
 const light=policyData.light,db=new LightModelDatabaseV1(":memory:"),now=10_000_000_000_000;
 const model=db.query(`select case
   when min(?1,coalesce(?2,1e18))<?3 then 'run'
   when not ?4 then 'run'
   when ?5 then 'run'
   when ?1>=?6 then 'promote'
   else 'refresh' end action,
  min(?1,coalesce(?2,1e18))>=?3 probed,
  (min(?1,coalesce(?2,1e18))>=?3 and ?4 and not ?5 and ?1<?6 and not (?7 is not null and ?7<?8)) start`);
 let cases=0;
 try{
  for(const age of[0,light.freshMilliseconds-1,light.freshMilliseconds,light.freshMilliseconds*3,light.promoteAfterMilliseconds-1,light.promoteAfterMilliseconds,light.refuseAfterMilliseconds+1])
   for(const since of[null,0,light.freshMilliseconds-1,light.freshMilliseconds,light.freshMilliseconds*40])
    for(const drifted of[false,true])for(const blocked of[false,true])for(const refreshedAge of[null,0,light.refreshDebounceMilliseconds-1,light.refreshDebounceMilliseconds]){
     if(since===null&&refreshedAge!==null)continue;
     const probes={drifted:0,blocked:0},plan=sealedLightActionV1({now,promotedAtMs:now-age,checked:since===null?undefined:{atMs:now-since,drifted:true,refreshedAtMs:refreshedAge===null?null:now-refreshedAge},drifted:()=>{probes.drifted++;return drifted;},blocked:()=>{probes.blocked++;return blocked;}});
     const expected=model.get(age,since,light.freshMilliseconds,drifted?1:0,blocked?1:0,light.promoteAfterMilliseconds,refreshedAge,light.refreshDebounceMilliseconds)as{action:"run"|"promote"|"refresh";probed:number;start:number};
     expect(plan.action,JSON.stringify({age,since,drifted,blocked,refreshedAge})).toBe(expected.action);
     expect(plan.probed).toBe(Boolean(expected.probed));
     expect(plan.start).toBe(Boolean(expected.start)&&Boolean(expected.probed));
     expect(probes.drifted).toBe(expected.probed?1:0);expect(probes.blocked).toBe(expected.probed&&drifted?1:0);
     cases++;
    }
 }finally{db.close();}
 expect(cases).toBe(7*2*2*(1+4*4));
});

test("what a command does with a snapshot under explicit promotion equals the verdict of an independent SQL model over the whole grid, it looks at the tree only when it must, and only an aged, restarted or settled (quiet for the settle window) unblocked drift promotes",()=>{
 const promotion=policyData.promotion,db=new LightModelDatabaseV1(":memory:"),now=10_000_000_000_000;
 expect(promotion.noticeMilliseconds).toBeGreaterThan(0);expect(promotion.noticeMilliseconds).toBeLessThan(promotion.agedMilliseconds);expect(promotion.agedMilliseconds).toBeLessThanOrEqual(4*3600000);expect(promotion.settleMilliseconds).toBeGreaterThan(0);expect(promotion.settleMilliseconds).toBeLessThan(promotion.noticeMilliseconds);
 const model=db.query(`with p as (select (?1>=?3 or ?8) u, ?10>=?9 q, (?1>=?3 or ?8 or coalesce(?2,1e18)>=case when ?7 then ?9 else ?6 end) probed)
  select case when probed and (u or q) and ?4 and not ?5 then 'promote' else 'run' end action, probed,
  case when probed then ?4 else ?7 end drifted,
  (probed and ?4 and not ((u or q) and not ?5)) notice,
  (probed and ?4 and not u) quietAsked, (probed and ?4 and (u or q)) blockedAsked from p`);
 let cases=0;
 try{
  for(const age of[0,promotion.noticeMilliseconds,promotion.agedMilliseconds-1,promotion.agedMilliseconds,promotion.agedMilliseconds*3])
   for(const since of[null,0,promotion.noticeMilliseconds-1,promotion.noticeMilliseconds,promotion.agedMilliseconds*2])
    for(const recorded of[false,true])for(const restarted of[false,true])for(const drifted of[false,true])for(const blocked of[false,true])for(const quiet of[promotion.settleMilliseconds-1,promotion.settleMilliseconds]){
     if(since===null&&recorded)continue;
     const probes={drifted:0,blocked:0,quiet:0},plan=sealedExplicitActionV1({now,promotedAtMs:now-age,checked:since===null?undefined:{atMs:now-since,drifted:recorded},restarted,drifted:()=>{probes.drifted++;return drifted;},changedAtMs:()=>{probes.quiet++;return now-quiet;},blocked:()=>{probes.blocked++;return blocked;}});
     const expected=model.get(age,since,promotion.agedMilliseconds,drifted?1:0,blocked?1:0,promotion.noticeMilliseconds,recorded?1:0,restarted?1:0,promotion.settleMilliseconds,quiet)as{action:"run"|"promote";probed:number;drifted:number;notice:number;quietAsked:number;blockedAsked:number};
     const label=JSON.stringify({age,since,recorded,restarted,drifted,blocked,quiet});
     expect(plan.action,label).toBe(expected.action);expect(plan.probed,label).toBe(Boolean(expected.probed));expect(plan.drifted,label).toBe(Boolean(expected.drifted));expect(plan.notice,label).toBe(Boolean(expected.notice));
     expect(probes.drifted).toBe(expected.probed?1:0);expect(probes.blocked).toBe(expected.blockedAsked);expect(probes.quiet).toBe(expected.quietAsked);
     cases++;
    }
 }finally{db.close();}
 expect(cases).toBe(5*(1+4*2)*2*2*2*2);
 const placeholders=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]!).sort();
 for(const language of["en","de"] as const)expect(placeholders(policyData.texts.unpromoted[language])).toEqual(["count","digest","first","promoted","variable"]);
});
import{mkdtempSync}from"node:fs";
import{tmpdir}from"node:os";
import{contentsVariableV1}from"../../../📥️source/🔏️closure/🧪️tests/🗃️contents/🟦️.ts";
import{ContentStoreV1,leaseContentsV1,manifestContentsV1,manifestTextV1}from"../../🌳️state/🟦️.ts";
test("the quiet time of a drift is the newest local change of its paths, a gone path counts by its nearest directory, and the settle window is shorter than the notice window",()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-changed-")),old=new Date(Date.now()-3600_000);
 try{
  mkdirSync(join(root,"a","b"),{recursive:true});writeFileSync(join(root,"a","b","x.ts"),"1");
  for(const path of[join(root,"a","b","x.ts"),join(root,"a","b"),join(root,"a"),root])utimesSync(path,old,old);
  const quiet=sealedChangedAtV1(root,["a/b/x.ts"]);
  expect(Date.now()-quiet).toBeLessThan(10_000);
  expect(sealedChangedAtV1(root,[])).toBe(0);
  expect(Math.abs(sealedChangedAtV1(root,["a/b/gone.ts"])-sealedChangedAtV1(root,["a/b"]))).toBeLessThan(1);
  expect(sealedChangedAtV1(root,["."])).toBeGreaterThan(0);
  expect(sealedChangedAtV1(root,["a/b/x.ts","a/b/gone.ts"])).toBeGreaterThanOrEqual(quiet);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("the light policy is ordered, its two messages exist in both languages with their placeholders, and the check record is closed, bound to one snapshot and written atomically",()=>{
 const light=policyData.light;
 expect(light.freshMilliseconds).toBeGreaterThan(0);expect(light.freshMilliseconds).toBeLessThan(light.promoteAfterMilliseconds);expect(light.promoteAfterMilliseconds).toBeLessThan(light.refuseAfterMilliseconds);expect(light.refreshDebounceMilliseconds).toBeGreaterThan(0);
 const placeholders=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]!).sort();
 for(const[key,names]of Object.entries({stale:["digest","minutes","pid"],refused:["digest","hours","rows"]}))for(const language of["en","de"] as const)expect(placeholders((policyData.texts as Record<string,Record<string,string>>)[key]![language]!),key+" "+language).toEqual(names);
 const w=makeFixtureWorkspaceV1("A");
 try{
  const entry=sealedEntryOfV1(w,fixtureEntryV1),digest="a".repeat(64),record={version:1 as const,entry:fixtureEntryV1,digest,atMs:5,drifted:true,refreshedAtMs:null};
  expect(readSealedCheckedV1(entry,digest)).toBeUndefined();
  mkdirSync(entry.directory,{recursive:true});writeSealedCheckedV1(entry,record);
  expect(readSealedCheckedV1(entry,digest)).toEqual(record);expect(readSealedCheckedV1(entry,"b".repeat(64))).toBeUndefined();
  expect(sealedCheckedOfV1({...record,extra:1})).toBeUndefined();expect(sealedCheckedOfV1({...record,drifted:"yes"})).toBeUndefined();expect(sealedCheckedOfV1({...record,atMs:-1})).toBeUndefined();expect(sealedCheckedOfV1({...record,refreshedAtMs:2.5})).toBeUndefined();expect(sealedCheckedOfV1({...record,digest:"zz"})).toBeUndefined();
  expect(readdirSync(entry.directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);
  writeFileSync(entry.checked,"{torn");expect(readSealedCheckedV1(entry,digest)).toBeUndefined();
  const document=new Ajv({strict:false}).addSchema(schema,"seal").compile({$ref:"seal#/definitions/Checked"});expect(document(record)).toBe(true);expect(document({...record,atMs:"x"})).toBe(false);
 }finally{rmSync(w,{recursive:true,force:true});}
});

test("a transient load failure (killed, no output, timed out) is recorded but retried on the unchanged tree, a deterministic one blocks it",async()=>{
 const w=world();await w.run();
 setFixtureTreeV1(w.root,"X");
 let loads=0,transient=true;
 const load=async()=>{loads++;return{ok:false as const,rows:[{path:"(load)",line:0,column:0,message:"killed"}],...transient?{transient:true as const}:{}};};
 expect((await w.run({load})).status).toBe("blocked");
 expect(readSealedBlockedV1(w.entry)).toMatchObject({transient:true});
 expect((await w.run({load})).status).toBe("blocked");
 expect(loads,"the unchanged tree was tried again").toBe(2);
 transient=false;
 expect((await w.run({load})).status).toBe("blocked");
 expect(readSealedBlockedV1(w.entry)).toMatchObject({transient:false});
 const before=loads;
 expect((await w.run({load})).status).toBe("blocked");
 expect(loads,"a deterministic failure holds the tree").toBe(before);
});

test("an entry whose source file is gone and that no kernel table names is retired with its store directory; known entries, entries with a file, entries with a live staged candidate and foreign directories stay",()=>{
 const w=makeFixtureWorkspaceV1("A");
 try{
  const entryOf=(name:string)=>sealedEntryOfV1(w,name),keep=entryOf(fixtureEntryV1);
  const seed=(name:string)=>{const entry=entryOf(name);mkdirSync(entry.directory,{recursive:true});const digest="a".repeat(64);writeFileSync(entry.pointer,JSON.stringify({version:1,entry:name,digest,loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]}));writeFileSync(entry.snapshot(digest),"x");return entry;};
  const present=seed(fixtureEntryV1),gone=seed("tool/removed-kernel.ts"),named=seed("tool/named-but-missing.ts"),leased=seed("tool/leased-missing.ts");
  writeFileSync(join(leased.directory,"c".repeat(64)+"."+process.pid+".stage.json"),"{}");
  const foreign=join(sealedStoreDirectoryV1(w),"not-an-entry");mkdirSync(foreign,{recursive:true});writeFileSync(join(foreign,"current.json"),"{torn");
  expect(existsSync(keep.directory)).toBe(true);
  const retired=retireOrphanedSealedEntriesV1(w,["tool/named-but-missing.ts"]);
  expect(retired).toEqual(["tool/removed-kernel.ts"]);
  expect(existsSync(gone.directory),"the orphan is gone").toBe(false);
  for(const stays of[present,named,leased])expect(existsSync(stays.directory),stays.entry).toBe(true);
  expect(existsSync(foreign)).toBe(true);
  expect(retireOrphanedSealedEntriesV1(w,["tool/named-but-missing.ts"]),"idempotent").toEqual([]);
 }finally{rmSync(w,{recursive:true,force:true});}
});

test("a file edited after a shared generation read it keeps no live stamp in the receipt, so the entry reads as drifted instead of fresh with stale bytes; a file edited before the generation began keeps its stamp",async()=>{
 const w=world("A"),begun=Date.now()-60_000,capture=async(signal:AbortSignal)=>{const read=await fixtureCaptureV1(w.root,fixtureEntryV1)(signal);setFixtureTreeV1(w.root,"B");return read;};
 const staged=await w.run({capture,generation:true,generationStartedMs:begun});
 const tree=readSealedReceiptV1(w.entry,staged.pointer.digest)!.tree!,helper=tree.files.find(row=>row[0].endsWith("helper.ts"))!;
 expect(helper[2]).toBe(sealedStaleStampV1);expect(tree.files.filter(row=>row[2]===sealedStaleStampV1).map(row=>row[0].split("/").at(-1))).toEqual(["helper.ts"]);
 expect(sealedTreeDriftV1(w.root,tree,w.policy)).toMatchObject({fresh:false,changed:[expect.stringContaining("helper.ts")]});
 setFixtureTreeV1(w.root,"A");expect(sealedTreeDriftV1(w.root,tree,w.policy).fresh,"back to the bytes the generation read").toBe(true);
 const before=world("A"),quiet=await before.run({generation:true,generationStartedMs:Date.now()+60_000});
 expect(readSealedReceiptV1(before.entry,quiet.pointer.digest)!.tree!.files.some(row=>row[2]===sealedStaleStampV1)).toBe(false);
});

test("a load-timeout of the candidate keeps the running snapshot, writes no blocked record and names the host load in both languages",async()=>{
 const w=world("A");await w.run();const before=readSealedPointerV1(w.entry)!.digest;setFixtureTreeV1(w.root,"B");
 const out=await w.run({load:async()=>({ok:false,rows:[],transient:true,loadTimeout:{milliseconds:240000,attempts:3}})});
 expect(out.status).toBe("load-timeout");expect(out.rows).toEqual([]);
 expect(readSealedBlockedV1(w.entry)).toBeUndefined();expect(readSealedPointerV1(w.entry)!.digest).toBe(before);
 expect(w.notices.join("")).toMatch(/not a file fault[\s\S]*kein Dateifehler/u);expect(w.notices.join("")).toContain("240000 ms in 3 attempt(s)");
});

test("current commands are the declared release-critical verbs, matched after the leading words and the options, and promote a drifted tree whatever the check record and quiet time say",async()=>{
 const{sealedCurrentCommandV1,sealedExplicitActionV1}=await import("../../🟦️.ts");
 expect(policyData.promotion.current.length).toBeGreaterThan(0);
 for(const argv of[["repo","run","repo-mcp:install"],["run","repo-mcp:install"],["repo","--language=en","run","--json","repo-mcp:install"],["run","repo:install","--force"]])expect(sealedCurrentCommandV1(argv),argv.join(" ")).toBe(true);
 for(const argv of[["repo","run","repo-mcp:build"],["repo","install"],["repo","tools","list"],["repo","run"],[]])expect(sealedCurrentCommandV1(argv),argv.join(" ")).toBe(false);
 const now=1_000_000,base={now,promotedAtMs:now-1000,checked:{atMs:now-1,drifted:false},restarted:false,changedAtMs:()=>now,blocked:()=>false};
 expect(sealedExplicitActionV1({...base,drifted:()=>true}),"an ordinary command runs the snapshot while the drift is fresh and unchecked").toMatchObject({action:"run",probed:false});
 expect(sealedExplicitActionV1({...base,drifted:()=>true,current:true})).toMatchObject({action:"promote",probed:true,drifted:true});
 expect(sealedExplicitActionV1({...base,drifted:()=>false,current:true}),"an unchanged tree needs no promotion").toMatchObject({action:"run",drifted:false});
 expect(sealedExplicitActionV1({...base,drifted:()=>true,blocked:()=>true}),"an ordinary command runs the last good snapshot of a blocked tree").toMatchObject({action:"run"});
 expect(sealedExplicitActionV1({...base,drifted:()=>true,blocked:()=>true,current:true}),"a current command asks the promotion, which reports the block and refuses the command").toMatchObject({action:"promote"});
});

test("the adoption fallback of a refused current command is declared by the policy, names the install sources the green generations declare and answers no other command line",async()=>{
 const{sealedAdoptionEnvironmentV1}=await import("../../🟦️.ts"),green=(await import("../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts")).GREEN_GENERATION_POLICY_V1,adoption=policyData.promotion.adoption;
 expect(adoption.environment).toBe(green.sourceEnvironment);expect([...adoption.from].sort()).toEqual([green.sourceGreen,green.sourceHeal].sort());expect(adoption.to).toBe(green.sourceAdopt);
 expect(adoption.from).not.toContain(green.sourceLive);expect(adoption.from).not.toContain(adoption.to);
 for(const command of adoption.commands)for(const source of adoption.from)expect(sealedAdoptionEnvironmentV1(["repo",...command],{[adoption.environment]:source}),source).toEqual({[adoption.environment]:adoption.to});
 for(const environment of[{},{[adoption.environment]:""},{[adoption.environment]:green.sourceLive},{[adoption.environment]:adoption.to},{SEMIO_OTHER:"green"}])expect(sealedAdoptionEnvironmentV1(adoption.commands[0]!,environment),JSON.stringify(environment)).toBeUndefined();
 expect(sealedAdoptionEnvironmentV1(["dev","browser-site","remodel","release"],{[adoption.environment]:green.sourceGreen})).toBeUndefined();
});

test("a readiness stage command promotes a drifted tree that was quiet for the stage window at once (no check window, no background refresh), keeps the snapshot of a moving or blocked tree, and the stage window is the quiet window of the source-in-flux gate",async()=>{
 const{sealedExplicitActionV1,sealedStageCommandV1}=await import("../../🟦️.ts"),flux=(await import("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌬️source-in-flux/🧬️schema/🔣️.json")).default.definitions.Policy.const,stage=policyData.promotion.stage,now=10_000_000_000_000;
 expect(stage.settleMilliseconds).toBe(flux.settleMilliseconds);
 expect(sealedStageCommandV1({[stage.environment]:stage.value})).toBe(true);
 for(const other of[undefined,"","0","true"])expect(sealedStageCommandV1({[stage.environment]:other}),String(other)).toBe(false);
 const base={now,promotedAtMs:now-stage.reuseMilliseconds,checked:{atMs:now-1_000,drifted:false},restarted:false,drifted:()=>true,changedAtMs:()=>now-stage.settleMilliseconds,blocked:()=>false};
 expect(sealedExplicitActionV1(base),"an ordinary command inside the notice window does not even look").toMatchObject({action:"run",probed:false});
 expect(sealedExplicitActionV1({...base,stage:true}),"a stage looks at once and promotes a quiet tree").toMatchObject({action:"promote",probed:true,drifted:true,notice:false});
 expect(sealedExplicitActionV1({...base,stage:true,changedAtMs:()=>now-stage.settleMilliseconds+1}),"a tree still moving keeps the snapshot and is announced").toMatchObject({action:"run",probed:true,drifted:true,notice:true});
 expect(sealedExplicitActionV1({...base,stage:true,blocked:()=>true}),"a tree known to be blocked keeps the snapshot").toMatchObject({action:"run",notice:true});
 expect(sealedExplicitActionV1({...base,stage:true,drifted:()=>false}),"an unchanged tree needs no promotion").toMatchObject({action:"run",drifted:false});
 expect(sealedExplicitActionV1({...base,stage:true,changedAtMs:()=>now-1,restarted:true}),"a restart promotes whatever the quiet time").toMatchObject({action:"promote"});
 const young={...base,promotedAtMs:now-stage.reuseMilliseconds+1,stage:true};
 expect(sealedExplicitActionV1(young),"a snapshot younger than the reuse window is shared by the stages of one round: no look at the tree, no promotion").toMatchObject({action:"run",probed:false,notice:false});
 expect(sealedExplicitActionV1({...young,restarted:true}),"a restart promotes a young snapshot too").toMatchObject({action:"promote"});
 expect(sealedExplicitActionV1({...young,current:true}),"a current command promotes whatever the age").toMatchObject({action:"promote"});
 expect(sealedExplicitActionV1({...young,promotedAtMs:now-policyData.promotion.agedMilliseconds}),"an aged snapshot promotes").toMatchObject({action:"promote"});
 expect(stage.reuseMilliseconds).toBeLessThan(policyData.promotion.agedMilliseconds);
});

test("a summary promotion judges a stored snapshot by its identity and never reads its text or loader, a changed tree still promotes, and the pointer equals the full answer",async()=>{
 const w=world(),load=async()=>({ok:true as const,milliseconds:1});
 const first=await w.run({load,summary:true});
 expect(first.status).toBe("promoted");
 const pointer=readSealedPointerV1(w.entry)!,full=await w.run({load});
 expect(full.status).toBe("fresh");expect(full.pointer).toEqual(pointer);expect(full.text.length).toBeGreaterThan(0);
 const reads=w.count.captures,summary=await w.run({load,summary:true});
 expect(summary.status).toBe("fresh");expect(summary.pointer).toEqual(pointer);expect(summary.text).toBe("");expect(summary.loader).toBe("");expect(w.count.captures).toBe(reads);
 setFixtureTreeV1(w.root,"B");
 const changed=await w.run({load,summary:true});
 expect(["promoted","refreshed"]).toContain(changed.status);expect(changed.pointer.digest).not.toBe(pointer.digest);
 rmSync(w.entry.snapshot(changed.pointer.digest),{force:true});
 expect((await w.run({load,summary:true})).status).not.toBe("fresh");
});

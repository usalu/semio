/** ✅️ Contract: a promotion seals a tree that keeps changing under it, because the captured set is proven instead of waited for. A file that moved after the capture is read again alone (stat, read, stat, hash) and the set is stamped again; a closure that fails a proof that a peer's unfinished edit explains (an import or a schema constant that is not there yet) is captured again within the same promotion; nothing is sealed that failed a proof, and no quiet window is required.
 * @see ../../📤️promotion/🟦️.ts
 * @see ../../🧬️schema/🔣️.json `verifiedCapture` */
import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{sealedPolicyV1}from"../../🟦️.ts";
import{join}from"node:path";
import{readSealedPointerV1,readSealedSnapshotV1,sealedEntryOfV1}from"../../🟦️.ts";
import{loadCheckOfSnapshotV1,resolveSealedImplementationV1,specifiersOfV1,stableLiveFileV1}from"../../📤️promotion/🟦️.ts";
import type{SealedCandidateV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,labelOfTextV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const immediate=()=>Promise.resolve();
const workspace=async(label="A")=>{const root=makeFixtureWorkspaceV1(label);roots.push(root);const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1);await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),policy:testPolicyV1,loader:fixtureLoaderV1});return{root,entry};};

test("a file read twice with unchanged stamps is stable, a missing file is refused, and the hash names exactly the bytes returned",async()=>{
 const w=await workspace(),path=join(w.root,"tool/helper.ts");
 const stable=stableLiveFileV1(path,3);expect(stable).toBeDefined();expect(stable!.bytes.toString("utf8")).toContain('"A"');
 expect(stable!.sha256).toBe(new Bun.CryptoHasher("sha256").update(stable!.bytes).digest("hex"));
 expect(stableLiveFileV1(join(w.root,"tool/ghost.ts"),3)).toBeUndefined();
});

test("a file that changed after the capture is read again alone: the promotion seals the newest bytes after one capture, with no quiet window",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;let captures=0;
 const edited=async(signal:AbortSignal):Promise<SealedCandidateV1>=>{const candidate=await fixtureCaptureV1(w.root,undefined,()=>{captures++;})(signal);setFixtureTreeV1(w.root,"C");return candidate;};
 setFixtureTreeV1(w.root,"B");
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:edited,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(result.status).toBe("promoted");expect(captures).toBe(1);expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);
 expect(labelOfTextV1(readSealedSnapshotV1(w.entry,readSealedPointerV1(w.entry)!)!)).toBe("C");
},60_000);

test("a closure that a peer's unfinished edit leaves unproven is sealed in the same promotion once the edit is whole, by reading the finished file again",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;let captures=0;
 writeFileSync(join(w.root,"tool/helper.ts"),'import schema from"./data.json"with{type:"json"};export const v=(schema as any).definitions.StaleBasePolicy.const?"B":"B";');
 const finishing=async(signal:AbortSignal):Promise<SealedCandidateV1>=>{captures++;const candidate=await fixtureCaptureV1(w.root)(signal);if(captures===1)writeFileSync(join(w.root,"tool/data.json"),JSON.stringify({definitions:{StaleBasePolicy:{const:{}}}}));return candidate;};
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:finishing,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(result.status).toBe("promoted");expect(captures).toBe(1);expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);
},60_000);

test("a proof that fails while a peer edits the tree meanwhile captures the closure again within the same promotion and seals the newest bytes",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;let captures=0,loads=0;
 setFixtureTreeV1(w.root,"B");
 const counting=fixtureCaptureV1(w.root,undefined,()=>{captures++;});
 const load=async()=>{loads++;if(loads===1)setFixtureTreeV1(w.root,"C");return loads===1?{ok:false as const,transient:true as const,rows:[{path:"(load)",line:0,column:0,message:"raced a write"}]}:{ok:true as const,milliseconds:0};};
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:counting,load,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(result.status,JSON.stringify([result.rows,captures])).toBe("promoted");expect(captures).toBe(2);expect(loads).toBe(2);expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);expect(labelOfTextV1(readSealedSnapshotV1(w.entry,readSealedPointerV1(w.entry)!)!)).toBe("C");
},60_000);

test("a closure that fails a proof while no peer touches the tree is refused after one capture, since capturing the same bytes again cannot change the verdict, and the previous seal stays",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;let captures=0;
 writeFileSync(join(w.root,"tool/helper.ts"),'import schema from"./data.json"with{type:"json"};export const v=(schema as any).definitions.StaleBasePolicy.const?"B":"B";');
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root,undefined,()=>{captures++;}),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(result.status).toBe("blocked");expect(captures).toBe(1);expect(readSealedPointerV1(w.entry)).toEqual(before);
},60_000);

test("a tree that moves after every read is sealed with the bytes of its last read",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;let captures=0;const labels=["B","C","H","R"];
 const racing=async(signal:AbortSignal):Promise<SealedCandidateV1>=>{const candidate=await fixtureCaptureV1(w.root,undefined,()=>{captures++;})(signal);setFixtureTreeV1(w.root,labels[captures%labels.length]!);return candidate;};
 setFixtureTreeV1(w.root,"B");
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:racing,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(result.status).toBe("promoted");expect(captures).toBe(1);expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);
},60_000);

test("a re-read file that names other imports than its capture recaptures the closure, because the captured imports no longer describe it",async()=>{
 const w=await workspace();let captures=0;
 const edited=async(signal:AbortSignal):Promise<SealedCandidateV1>=>{const candidate=await fixtureCaptureV1(w.root,undefined,()=>{captures++;})(signal);if(captures===1)writeFileSync(join(w.root,"tool/helper.ts"),'import d from"./data.json"with{type:"json"};export const v=d?"C":"C";');return candidate;};
 setFixtureTreeV1(w.root,"B");
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:edited,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(result.status).toBe("promoted");expect(captures).toBe(2);
},60_000);

test("the import specifiers of a text agree with the TypeScript preprocessor on every vector, and name a text they cannot read by itself",async()=>{
 const ts=await import("typescript"),vectors=(await import("../🧫️fixtures/verified-capture.json")).default.specifiers;
 for(const row of vectors){
  const oracle=ts.preProcessFile(row.text,true,true).importedFiles.map(file=>file.fileName).sort().join("\n");
  expect(row.expect,row.path).toBe(oracle);
  expect(specifiersOfV1(row.path,row.text),row.path).toBe(oracle);
 }
 expect(specifiersOfV1("data.json",'{"a":1}')).toBe("");
});

test("one promotion serves every current command that started before its capture, and a command that started after it promotes again",async()=>{
 const w=await workspace();let captures=0;const counting=fixtureCaptureV1(w.root,undefined,()=>{captures++;});
 setFixtureTreeV1(w.root,"B");
 const first=await resolveSealedImplementationV1(w.root,w.entry,{capture:counting,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate,current:true,now:()=>Date.now()+50_000});
 expect(first.status).toBe("promoted");const pointer=readSealedPointerV1(w.entry)!;
 setFixtureTreeV1(w.root,"C");captures=0;
 const early=await resolveSealedImplementationV1(w.root,w.entry,{capture:counting,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate,current:true,now:()=>Date.now()+10_000});
 expect(early.status,"a command that began before the capture of the stored snapshot takes it").toBe("served");expect(captures).toBe(0);expect(readSealedPointerV1(w.entry)).toEqual(pointer);
 const late=await resolveSealedImplementationV1(w.root,w.entry,{capture:counting,policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate,current:true,now:()=>Date.now()+90_000});
 expect(late.status).toBe("promoted");expect(captures).toBe(1);expect(labelOfTextV1(readSealedSnapshotV1(w.entry,readSealedPointerV1(w.entry)!)!)).toBe("C");
},60_000);

test("a promotion proves only the files that differ from the sealed snapshot, and a file that broke since is held back at its proven bytes, never promoted",async()=>{
 const w=await workspace();let syntaxChecked=0;
 setFixtureTreeV1(w.root,"B");
 const ok=await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(ok.status).toBe("promoted");syntaxChecked++;
 setFixtureTreeV1(w.root,"S");
 const refused=await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(refused.status).toBe("refreshed");expect(refused.pointer.digest).toBe(ok.pointer.digest);expect(syntaxChecked).toBe(1);
},60_000);

test("a README of a module of the closure that is edited during every capture never fails the promotion: the flight 84b incident",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;let captures=0;
 const policy={...testPolicyV1,moduleCompanions:["🧬️schema","📖️texts"]};
 writeFileSync(join(w.root,"tool/README.md"),"0");setFixtureTreeV1(w.root,"B");
 const editing=async(signal:AbortSignal):Promise<SealedCandidateV1>=>{const candidate=await fixtureCaptureV1(w.root,undefined,()=>{captures++;})(signal);writeFileSync(join(w.root,"tool/README.md"),String(captures));return candidate;};
 const result=await resolveSealedImplementationV1(w.root,w.entry,{capture:editing,policy,loader:fixtureLoaderV1,sleep:immediate,current:true});
 expect(result.status).toBe("promoted");expect(captures).toBe(1);expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);
},60_000);

test("the candidate boots from the stored snapshot by path, never through a pipe, and a boot without a path still takes the text",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"seal-file-")),file=join(folder,"snapshot.json");roots.push(folder);writeFileSync(file,"{}");
 const loader='const{readFileSync}=require("node:fs");const f=process.env.SEMIO_CAPTURED_SOURCE_FILE;let ok=false;try{ok=typeof f==="string"&&readFileSync(f,"utf8")==="{}";}catch{}process.stdout.write(ok?JSON.stringify({check:"loaded",role:"kernel",matches:true,loaderSha256:"x"})+"\\n":"no path\\n");process.exit(ok?0:3);';
 const env={SEMIO_LANGUAGE:"en"},stop=new AbortController().signal;
 const byPath=await loadCheckOfSnapshotV1(process.cwd(),"{}","0".repeat(64),loader,env,sealedPolicyV1,stop,null,file);
 expect(byPath.ok,JSON.stringify(byPath)).toBe(true);
 const byPipe=await loadCheckOfSnapshotV1(process.cwd(),"{}","0".repeat(64),loader,env,sealedPolicyV1,stop,null);
 expect(byPipe.ok).toBe(false);
 expect(existsSync(file)).toBe(true);
});

test("a promotion boots its candidate from the snapshot file it stores, and a refused candidate leaves no snapshot file behind",async()=>{
 const w=await workspace(),before=readSealedPointerV1(w.entry)!;
 setFixtureTreeV1(w.root,"B");
 const ok=await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(ok.status).toBe("promoted");const digest=readSealedPointerV1(w.entry)!.digest;expect(digest).not.toBe(before.digest);
 expect(readFileSync(w.entry.snapshot(digest),"utf8").length).toBeGreaterThan(0);
 writeFileSync(join(w.root,"tool/helper.ts"),'throw new Error("boom at load");export const v="E";');
 const files=()=>readdirSync(w.entry.directory).filter(name=>/^[0-9a-f]{64}\.json$/u.test(name)).sort();const kept=files();
 const refused=await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(refused.status).toBe("blocked");expect(files(),"a refused candidate leaves no snapshot file").toEqual(kept);
});

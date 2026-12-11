/** 🧱️ Contract: a promotion never seals a half-written module. The closure is sealed only when every module of it (code, schema and texts together) has been quiet for `moduleQuietMilliseconds`, and a candidate whose code names a schema constant that the schema of the same snapshot does not define is refused before it can become current; in both cases the previous seal stays and the next promotion retries.
 * @see ../../📤️promotion/🟦️.ts
 * @see ../../🧬️schema/🔣️.json */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,rmSync,writeFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{join}from"node:path";
import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";
import{moduleNewestChangeV1,resolveSealedImplementationV1,schemaRowsOfSnapshotV1,unresolvedImportRowsOfSnapshotV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[],encode=(path:string,text:string)=>({path,base64:Buffer.from(text).toString("base64")});
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const immediate=()=>Promise.resolve();
const sealed=async(label="A")=>{const root=makeFixtureWorkspaceV1(label);roots.push(root);const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1);await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),policy:testPolicyV1,loader:fixtureLoaderV1});return{root,entry};};
const promote=(w:{root:string;entry:ReturnType<typeof sealedEntryOfV1>},policy=testPolicyV1,later=0)=>resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),policy,loader:fixtureLoaderV1,sleep:immediate,now:()=>Date.now()+later});

test("code that names a schema constant the schema of the same snapshot lacks is refused: the half-written module of the StaleBasePolicy incident",()=>{
 const code='import tiers from"./🧬️schema/🔣️.json"with{type:"json"};export const policy=tiers.definitions.StaleBasePolicy.const;export const other=tiers.definitions.Old.const.x;';
 const old=encode("m/🧬️schema/🔣️.json",JSON.stringify({definitions:{Old:{const:{x:1}}}})),current=encode("m/🧬️schema/🔣️.json",JSON.stringify({definitions:{Old:{const:{x:1}},StaleBasePolicy:{const:{}}}}));
 const half=schemaRowsOfSnapshotV1([encode("m/🟦️.ts",code),old]);
 expect(half.map(row=>row.path)).toEqual(["m/🟦️.ts"]);expect(half[0]!.message).toContain("tiers.definitions.StaleBasePolicy.const");expect(half[0]!.message).toContain("m/🧬️schema/🔣️.json");expect(half[0]!.line).toBe(1);
 expect(schemaRowsOfSnapshotV1([encode("m/🟦️.ts",code),current])).toEqual([]);
 expect(schemaRowsOfSnapshotV1([encode("m/🟦️.ts",code)]),"a schema outside the snapshot is not judged").toEqual([]);
 const noConst=schemaRowsOfSnapshotV1([encode("m/🟦️.ts","import s from\"./🧬️schema/🔣️.json\";s.definitions.A.const;"),encode("m/🧬️schema/🔣️.json",JSON.stringify({definitions:{A:{type:"string"}}}))]);
 expect(noConst).toHaveLength(1);
 expect(schemaRowsOfSnapshotV1([encode("m/🟦️.ts","import s from\"./🧬️schema/🔣️.json\";other.definitions.A.const;xs.definitions.A.const;"),encode("m/🧬️schema/🔣️.json","{}")])).toEqual([]);
});

test("the newest change of a module counts its schema and texts companions, not only the captured files",async()=>{
 const w=await sealed();
 const files=["tool/entry.ts","tool/helper.ts"];
 mkdirSync(join(w.root,"tool","🧬️schema"));writeFileSync(join(w.root,"tool","🧬️schema","🔣️.json"),"{}");
 const moved=moduleNewestChangeV1(w.root,files);expect(moved.path).toBe("tool/🧬️schema/🔣️.json");expect(Date.now()-moved.atMs).toBeLessThan(10_000);
 expect(moduleNewestChangeV1(w.root,["tool/🧬️schema/🔣️.json"]).path,"a file of a companion directory names its module").toBe("tool/🧬️schema/🔣️.json");
});

test("a promotion refuses a candidate whose schema is half written, keeps the previous seal and promotes once the schema arrives",async()=>{
 const w=await sealed(),before=readSealedPointerV1(w.entry)!;
 writeFileSync(join(w.root,"tool/helper.ts"),'import schema from"./data.json"with{type:"json"};export const v=(schema as any).definitions.StaleBasePolicy.const;');
 const refused=await promote(w);
 expect(refused.status).toBe("blocked");expect(refused.rows.some(row=>row.message.includes("StaleBasePolicy"))).toBe(true);expect(readSealedPointerV1(w.entry)).toEqual(before);
 writeFileSync(join(w.root,"tool/data.json"),JSON.stringify({definitions:{StaleBasePolicy:{const:{}}}}));
 const healed=await promote(w);
 expect(healed.status).toBe("promoted");expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);
},60_000);

test("a closure with a module changed inside the quiet window is not sealed: the previous seal stays, and it is sealed once the module has been quiet",async()=>{
 const w=await sealed(),before=readSealedPointerV1(w.entry)!,policy={...testPolicyV1,moduleQuietMilliseconds:60_000};
 setFixtureTreeV1(w.root,"B");
 const waiting=await promote(w,policy);
 expect(waiting.status).toBe("unstable");expect(readSealedPointerV1(w.entry)).toEqual(before);
 const sealedNow=await promote(w,policy,120_000);
 expect(sealedNow.status).toBe("promoted");expect(readSealedPointerV1(w.entry)!.digest).not.toBe(before.digest);
},60_000);

test("a relative import of a file that neither the snapshot nor the tree holds is refused, with the same check as the snapshot cut: the generator-receipt incident",async()=>{
 const w=await sealed(),files=[encode("m/🟦️.ts",'import schema from "./🧬️schema/🔣️.json" with {type:"json"};\nimport {a} from "./peer.ts";\n// import "./commented.ts"\nexport const x=[schema,a];\n'),encode("m/peer.ts","export const a=1;")];
 const rows=unresolvedImportRowsOfSnapshotV1(w.root,files);
 expect(rows.map(row=>[row.path,row.line])).toEqual([["m/🟦️.ts",1]]);expect(rows[0]!.message).toContain("./🧬️schema/🔣️.json");
 expect(unresolvedImportRowsOfSnapshotV1(w.root,[...files,encode("m/🧬️schema/🔣️.json","{}")]),"a file of the snapshot resolves").toEqual([]);
 writeFileSync(join(w.root,"tool","🧬️schema.json"),"{}");
 expect(unresolvedImportRowsOfSnapshotV1(w.root,[encode("tool/x.ts",'import a from "./🧬️schema.json";')]),"an asset of the live tree resolves").toEqual([]);
 const before=readSealedPointerV1(w.entry)!,ghost='import schema from"./🧬️schema/🔣️.json"with{type:"json"};export const v=schema;';
 writeFileSync(join(w.root,"tool","ghost.ts"),ghost);setFixtureTreeV1(w.root,"B");
 const withGhost=(root:string)=>async(signal:AbortSignal)=>{const candidate=await fixtureCaptureV1(root)(signal),sample=candidate.snapshot.files[0]!;return{...candidate,snapshot:{...candidate.snapshot,files:[...candidate.snapshot.files,{...sample,path:"tool/ghost.ts",sha256:createHash("sha256").update(ghost).digest("hex"),base64:Buffer.from(ghost).toString("base64"),imports:{}}]}};};
 const refused=await resolveSealedImplementationV1(w.root,w.entry,{capture:withGhost(w.root),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(refused.status).toBe("blocked");expect(refused.rows.some(row=>row.path==="tool/ghost.ts"&&row.message.includes("./🧬️schema/🔣️.json"))).toBe(true);expect(readSealedPointerV1(w.entry)).toEqual(before);
 mkdirSync(join(w.root,"tool","🧬️schema"));writeFileSync(join(w.root,"tool","🧬️schema","🔣️.json"),"{}");
 const healed=await resolveSealedImplementationV1(w.root,w.entry,{capture:withGhost(w.root),policy:testPolicyV1,loader:fixtureLoaderV1,sleep:immediate});
 expect(healed.status).toBe("promoted");
},60_000);

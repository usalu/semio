import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "./dwg-original-save-contract.json" with {type:"json"};
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const shell="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const load=(path:string)=>import(pathToFileURL(resolve(process.cwd(),shell,path)).href);
const { stageOriginalNaturalFileV1, holdOriginalNaturalFileV1, findOriginalNaturalFileV1, forgetOriginalNaturalFileV1, sameOriginalNaturalRevisionV1 } = await load("📤️document-transfer-tabs/📥️original-natural-file/🟦️.ts");
const { keepArtifactOpeningV1 } = await load("🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts");

test("original bytes require the same owner, format and archive", async () => {
  const owner={}, other={}, signal=new AbortController().signal;
  const source=await stageOriginalNaturalFileV1(new Blob([Uint8Array.from(fixture.source)]),signal,()=>{});
  holdOriginalNaturalFileV1(owner,fixture.format,source,Uint8Array.from(fixture.archive));
  for (const row of fixture.cases) {
    const found=await findOriginalNaturalFileV1(row.sameOwner?owner:other,row.format,Uint8Array.from(row.archive),signal);
    expect(found !== null).toBe(row.original);
    if(found) expect(Buffer.from(blake3(new Uint8Array(await found.arrayBuffer())))).toEqual(Buffer.from(blake3(Uint8Array.from(fixture.source))));
  }
  forgetOriginalNaturalFileV1(owner);
  expect(await findOriginalNaturalFileV1(owner,fixture.format,Uint8Array.from(fixture.archive),signal)).toBeNull();
});

test("revision identity fails closed on replacement", () => {
  const identity={app_instance_id:7,parent_document_id:"doc",base_revision:10n};
  expect(sameOriginalNaturalRevisionV1(7,identity,identity,identity)).toBe(true);
  expect(sameOriginalNaturalRevisionV1(7,identity,{...identity,base_revision:11n},identity)).toBe(false);
  expect(sameOriginalNaturalRevisionV1(7,identity,identity,{...identity,parent_document_id:"other"})).toBe(false);
  expect(sameOriginalNaturalRevisionV1(7,identity,identity,{...identity,app_instance_id:8})).toBe(false);
  expect(sameOriginalNaturalRevisionV1(7,{...identity,parent_document_id:null},identity,identity)).toBe(false);
});

test("failed publication discards its original and retires its attachment", async () => {
  for (const mode of ["refused","thrown","cancel"]) {
    const owner={}, controller=new AbortController(), source=new Blob(["AC1024"]), bytes=Uint8Array.of(1,2);
    let closed=false;
    const run=keepArtifactOpeningV1({
      name:"x.dwg",schema:"stdio.dwg",surface:{pluginId:"stdio-cad",appId:"editor"},dataDir:"/tmp/virtual",nowMs:1,signal:controller.signal,current:()=>true,progress:()=>{},
      identity:async()=>({parent_document_id:"doc"}),archive:async()=>({parent_pack:[1],parent_spr:[2],members:[]}),write:async()=>true,
      attach:async()=>({runtimeKey:"doc",clientInstanceId:"client"}),record:async()=>true,
      publish:async()=>{try{holdOriginalNaturalFileV1(owner,fixture.format,source,bytes);if(mode==="cancel")controller.abort(Error("cancelled"));controller.signal.throwIfAborted();if(mode==="thrown")throw Error("failed");forgetOriginalNaturalFileV1(owner);return false}catch(error){forgetOriginalNaturalFileV1(owner);throw error}},
      close:async()=>{closed=true},unlist:async()=>{},report:()=>{},
    });
    await expect(run).rejects.toThrow();
    expect(closed).toBe(true);
    expect(await findOriginalNaturalFileV1(owner,fixture.format,bytes,new AbortController().signal)).toBeNull();
  }
});

test("production scope joins the guarded open and unchanged-save paths", async () => {
  const scope=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx").text();
  const after=(needle:string,anchor:string)=>scope.indexOf(needle)>scope.indexOf(anchor)&&scope.includes(anchor);
  expect(after("const staged = await stageOriginalNaturalFileV1", 'throw new PickedFileRefusedV1("file-too-large")')).toBe(true);
  expect(scope.includes("sourceRevision = route.confirmedRevision")).toBe(true);
  expect(scope.includes("sameOriginalNaturalRevisionV1(instanceId, beforeOriginal, afterOriginal, current)")).toBe(true);
  expect(scope.includes("holdOriginalNaturalFileV1(entries[0]!")).toBe(true);
  expect(scope.includes("findOriginalNaturalFileV1(attached.entry, format.formatKind, attached.expected")).toBe(true);
  expect(scope.includes("if (!published && boundOriginal !== undefined) forgetOriginalNaturalFileV1(boundOriginal)")).toBe(true);
  expect(after("downloadMediaExportBlob(file, original)", "await verifyDelivery();")).toBe(true);
});

test("oversize admission and staging cancellation do not import a file", async () => {
  const {openPickedFileV1}=await load("📂️picked-file-opening/🟦️.ts");
  for(const mode of ["oversize","cancel-stage"]) {
    const controller=new AbortController(), counts={stage:0,imported:0,committed:0,outcome:""};
    const file=new File([new Uint8Array((1<<20)+1)],"fixture.dwg",{type:"image/vnd.dwg"});
    await openPickedFileV1({
      select:async()=>file,claim:()=>true,release:()=>{},
      track:()=>({signal:controller.signal,cancel:()=>controller.abort(Error("cancelled")),finish:()=>{},progress:()=>controller.abort(Error("cancelled"))}),
      route:async()=>({kind:"routed",artifactRef:"s.stdio.dwg@ac1024/*",resolution:{format:{kindId:"dwg",shortId:"dwg",aliases:[],mimes:["image/vnd.dwg"],extensions:[".dwg"]},basis:"extension",mimeDisagreesWith:null}}),
      resolveOwner:async()=>({}),admit:()=>mode==="oversize"?"file-too-large":null,
      importInto:async(_owner,picked,task)=>{counts.stage++;await stageOriginalNaturalFileV1(picked,task.signal,task.progress);counts.imported++;return 1},
      commit:async()=>{counts.committed++;return true},destroy:async()=>{},report:()=>{},notify:outcome=>{counts.outcome=outcome.kind},
    });
    expect(counts.outcome).toBe(mode==="oversize"?"refused":"cancelled");
    expect(counts.stage).toBe(mode==="oversize"?0:1);
    expect(counts.imported).toBe(0);
    expect(counts.committed).toBe(0);
  }
});

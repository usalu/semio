import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { ifcScopeEvidencePathV1, publishVerifiedIfcScopeEvidenceV1, readVerifiedIfcScopeEvidenceV1 } from "./bim-ifc-scope-evidence.ts";

const digest = (value: string) => value.repeat(64);
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const json = (value: unknown) => Buffer.from(JSON.stringify(value, null, 2) + "\n");

async function sample(sourcePin = digest("1")) {
  const parent = join(import.meta.dirname, "🗑️generated");
  await mkdir(parent, { recursive: true });
  const root = await mkdtemp(join(parent, "is-"));
  const key = { root, sourcePin, candidatePin: digest("2"), buildPin: digest("3"), signal: new AbortController().signal };
  const shared = { sourceCut: digest("4"), componentSha256: digest("5"), releaseSha256: sha(Buffer.from("release descriptor")) };
  const files = new Map<string, Uint8Array>();
  const [{ browserSuiteIdentityV1 }, column, slab, section, wall, beam, opening, roof] = await Promise.all([
    import("./bim-browser-suite.mjs"), import("./bim-ifc-column-placement-proof.ts"),
    import("./bim-ifc-slab-placement-proof.ts"), import("./bim-section-pagination-proof.ts"), import("./bim-ifc-wall-body-proof.ts"), import("./bim-ifc-beam-body-proof.ts"), import("./bim-ifc-opening-body-proof.ts"), import("./bim-ifc-roof-body-proof.ts"),
  ]);
  const standard = (await browserSuiteIdentityV1({ signal: key.signal, profile: "standard" })).manifest.files;
  const scopePaths = { column: column.ifcColumnPlacementScopeFilesV1, slab: slab.ifcSlabPlacementScopeFilesV1, section: section.sectionScopeFilesV1, wall: wall.ifcWallBodyScopeFilesV1, beam: beam.ifcBeamBodyScopeFilesV1, opening: opening.ifcOpeningBodyScopeFilesV1, roof: roof.ifcRoofBodyScopeFilesV1 };
  const pointer = async (kind: "column" | "slab" | "section" | "wall" | "beam" | "opening" | "roof") => {
    const name = kind === "section" ? "section-pagination" : kind === "wall" ? "ifc-wall-body" : kind === "beam" ? "ifc-beam-body" : kind === "opening" ? "ifc-opening-body" : kind === "roof" ? "ifc-roof-body" : "ifc-" + kind + "-placement";
    const folder = join(root, "acceptance-" + kind);
    const result = kind === "column" ? { columns: 4, skipped: 2 } : kind === "slab" ? { slabs: 2 } : kind === "wall" ? { walls: 66, selected: "ifc-wall-1" } : kind === "beam" ? { beams: 1, id: "ifc-0000000000000000000012" } : kind === "opening" ? { openings: 1, id: "ifc-0000000000000000000300", offset: 0.45 } : kind === "roof" ? { roofs: 1, id: "ifc-0000000000000000000302", base: 3 } : { view: "Section-1", targets: 70 };
    const results = ["en", "de"].map(language => ({ language, ...result }));
    const inputs = [...standard, ...await Promise.all(scopePaths[kind].map(async path => {
      const bytes = await readFile(join(import.meta.dirname, path));
      return { path, size: bytes.length, sha256: sha(bytes) };
    }))];
    const browser = json({ component: shared.componentSha256, results });
    const data = json({
      schema: "bim-" + name + "-scoped-proof/v1", sourcePin: key.sourcePin, candidatePin: key.candidatePin, buildPin: key.buildPin,
      ...shared, inputs, results, scopeInputsSha256: sha(json({ version: 1, files: inputs })), browserResultSha256: sha(browser),
    });
    const path = join(folder, name + "-scoped-proof.json");
    files.set(join(folder, name, name + "-result.json"), browser);
    files.set(join(folder, "pages-browser-suite.json"), json({ version: 1, files: inputs }));
    files.set(join(folder, "candidate.json"), json({ receiptSha256: key.candidatePin, release: "release descriptor" }));
    files.set(path, data);
    return { path, pin: sha(data) };
  };
  const pointers = { column: await pointer("column"), slab: await pointer("slab"), section: await pointer("section"), wall: await pointer("wall"), beam: await pointer("beam"), opening: await pointer("opening"), roof: await pointer("roof") };
  const read = async (path: string): Promise<Uint8Array | undefined> => {
    if (files.has(path)) return files.get(path);
    try { return await readFile(path); }
    catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined; throw error; }
  };
  return { key, shared, files, pointers, read, close: () => rm(root, { recursive: true, force: true }) };
}


import { extendedIfcReviewPinV1, publishExtendedIfcScopeEvidenceV1, readExtendedIfcScopeEvidenceV1 } from "./bim-ifc-extended-scope-evidence.ts";
import { ifcLturnScopeFilesV1 } from "./bim-ifc-lturn-proof.ts";
import { ifcStoreyScopeFilesV1 } from "./bim-ifc-storey-proof.ts";
import storey from "./bim-ifc-storey-spec.ts";
import stair from "./bim-ifc-lturn-spec.ts";
async function makeExtra(key:any, shared:any, files:Map<string,Uint8Array>) {
 const {browserSuiteIdentityV1}=await import("./bim-browser-suite.mjs");const standard=(await browserSuiteIdentityV1({signal:key.signal,profile:"standard"})).manifest.files;
 const make=async (role:"lturn"|"storey")=>{
  const name="ifc-"+role, folder=join(key.root,"acceptance-"+role), list=role==="lturn"?ifcLturnScopeFilesV1:ifcStoreyScopeFilesV1;
  const inputs=[...standard,...await Promise.all(list.map(async path=>{const b=await readFile(join(import.meta.dirname,path));return {path,size:b.length,sha256:sha(b)};}))];
  const results=role==="lturn"?["en","de"].flatMap(language=>["m","mm"].map(unit=>({language,unit,stairs:1,id:stair.stairId}))):["en","de"].flatMap(language=>storey.fixtures.map(fixture=>({language,fixture:fixture.kind,measurements:storey.measurements})));
  const browser=json({component:shared.componentSha256,results}),suite=json({version:1,files:inputs});
  const body=json({schema:"bim-"+name+"-scoped-proof/v1",sourcePin:key.sourcePin,candidatePin:key.candidatePin,buildPin:key.buildPin,...shared,inputs,results,scopeInputsSha256:sha(suite),browserResultSha256:sha(browser)});
  const path=join(folder,name+"-scoped-proof.json");files.set(path,body);files.set(join(folder,name,name+"-result.json"),browser);files.set(join(folder,"pages-browser-suite.json"),suite);files.set(join(folder,"candidate.json"),json({receiptSha256:key.candidatePin,release:"release descriptor"}));return {path,pin:sha(body)};
 };return {lturn:await make("lturn"),storey:await make("storey")};
}


test("extended checkpoint requires both exact candidate-bound scoped producers", async () => {
 const { key, shared, files, pointers, read, close } = await sample();
 try {
  const original = await publishVerifiedIfcScopeEvidenceV1(key, pointers, read, shared);
  const extra = await makeExtra(key, shared, files);
  const args = { ...key, runtime: shared, reviewPin: extendedIfcReviewPinV1 };
  await expect(publishExtendedIfcScopeEvidenceV1(args, { original, lturn: extra.lturn, storey: undefined } as any, read)).rejects.toThrow();
  const receipt = await publishExtendedIfcScopeEvidenceV1(args, { original, ...extra }, read);
  expect(await readExtendedIfcScopeEvidenceV1(args, read)).toEqual(receipt);
  files.set(join(key.root, "acceptance-storey", "ifc-storey", "ifc-storey-result.json"), json({ altered: true }));
  await expect(readExtendedIfcScopeEvidenceV1(args, read)).rejects.toThrow();
 } finally { await close(); }
});

test("self-consistent forged producer inputs, wrong runtime and incomplete results fail", async () => {
 const { key, shared, files, pointers, read, close } = await sample();
 try {
  const original = await publishVerifiedIfcScopeEvidenceV1(key, pointers, read, shared);
  const extra = await makeExtra(key, shared, files);
  const args = { ...key, runtime: shared, reviewPin: extendedIfcReviewPinV1 };
  const path = extra.lturn.path, old = files.get(path)!;
  const proof = JSON.parse(Buffer.from(old).toString());
  const suitePath = join(key.root, "acceptance-lturn", "pages-browser-suite.json");
  const oldSuite = files.get(suitePath)!;
  const altered = proof.inputs.map((r:any) => r.path === "bim-ifc-lturn-browser.ts" ? {...r, sha256:digest("f")} : r);
  const suite = json({version:1,files:altered}); files.set(suitePath,suite);
  const forged = json({...proof,inputs:altered,scopeInputsSha256:sha(suite)}); files.set(path,forged);
  await expect(publishExtendedIfcScopeEvidenceV1(args,{original,...extra,lturn:{path,pin:sha(forged)}},read)).rejects.toThrow();
  files.set(path,old);files.set(suitePath,oldSuite);
  await expect(publishExtendedIfcScopeEvidenceV1({...args,runtime:{...shared,componentSha256:digest("f")}},{original,...extra},read)).rejects.toThrow();
  const results=proof.results.slice(1), result=json({component:shared.componentSha256,results});
  files.set(join(key.root,"acceptance-lturn","ifc-lturn","ifc-lturn-result.json"),result);
  const incomplete=json({...proof,results,browserResultSha256:sha(result)});files.set(path,incomplete);
  await expect(publishExtendedIfcScopeEvidenceV1(args,{original,...extra,lturn:{path,pin:sha(incomplete)}},read)).rejects.toThrow();
 } finally { await close(); }
});

test("schema oracle and all IFC proofs retain the exact source identity", async () => {
 const {key,shared,files,pointers,read,close}=await sample();
 try {
  const original=await publishVerifiedIfcScopeEvidenceV1(key,pointers,read,shared),extra=await makeExtra(key,shared,files);
  const args={...key,runtime:shared,reviewPin:extendedIfcReviewPinV1};
  const checkpoint=await publishExtendedIfcScopeEvidenceV1(args,{original,...extra},read);
  const Ajv=(await import("ajv")).default;const schema=JSON.parse(await readFile(join(import.meta.dirname,"bim-ifc-extended-scope-evidence.schema.json"),"utf8"));const validate=new Ajv().compile(schema);
  const data=JSON.parse((await readFile(checkpoint.path)).toString());expect(validate(data)).toBe(true);expect(validate({...data,proofs:{...data.proofs,storey:undefined}})).toBe(false);
  await expect(readExtendedIfcScopeEvidenceV1({...args,reviewPin:digest("f")},read)).rejects.toThrow();
  for(const role of ["lturn","storey"] as const){
   const path=extra[role].path,old=files.get(path)!,proof=JSON.parse(Buffer.from(old).toString());
   for(const field of ["sourcePin","candidatePin","buildPin","sourceCut","componentSha256","releaseSha256"]){const altered=json({...proof,[field]:digest("f")});files.set(path,altered);await expect(publishExtendedIfcScopeEvidenceV1(args,{original,...extra,[role]:{path,pin:sha(altered)}},read)).rejects.toThrow();}
   files.set(path,old);
  }
  files.set(pointers.roof.path,json({altered:true}));await expect(readExtendedIfcScopeEvidenceV1(args,read)).rejects.toThrow();
 } finally {await close();}
});

test("byte-consistent incorrect Storey geometry and mismatched producers are refused", async()=>{
 const {key,shared,files,pointers,read,close}=await sample();
 try {
  const original=await publishVerifiedIfcScopeEvidenceV1(key,pointers,read,shared),extra=await makeExtra(key,shared,files),args={...key,runtime:shared,reviewPin:extendedIfcReviewPinV1};
  const path=extra.storey.path,proof=JSON.parse(Buffer.from(files.get(path)!).toString());
  const browserPath=join(key.root,"acceptance-storey","ifc-storey","ifc-storey-result.json");
  const results=proof.results.map((r:any,i:number)=>i===1?{...r,measurements:{...r.measurements,groundHeight:0}}:r);
  const browser=json({component:shared.componentSha256,results});files.set(browserPath,browser);const bad=json({...proof,results,browserResultSha256:sha(browser)});files.set(path,bad);
  await expect(publishExtendedIfcScopeEvidenceV1(args,{original,...extra,storey:{path,pin:sha(bad)}},read)).rejects.toThrow();
  await expect(publishExtendedIfcScopeEvidenceV1(args,{original,...extra,storey:extra.lturn},read)).rejects.toThrow();
 } finally {await close();}
});

test("combined source promotion uses the real extended checkpoint and exact selected ancestry",async()=>{
 const parent={schema:"semio.bim.candidate-source/v1",digest:digest("1"),sourceCut:digest("2"),closure:digest("3"),reportPin:digest("4"),reviewPin:digest("5"),followups:[digest("6")],sourceLayer:{reviewReceipt:extendedIfcReviewPinV1}},parentBytes=json(parent);
 const source=json({...parent,digest:digest("7"),followups:[...parent.followups,digest("8")],sourceLayer:{parentReceipt:sha(parentBytes),parentDigest:parent.digest,reviewReceipt:"10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b",receipt:digest("8"),closure:digest("9")}});
 const {key,shared,files,pointers,read,close}=await sample(sha(source));
 try {
  const {verifySelectedBimSourceScopeV1}=await import("./bim-pages-promotion.ts");
  files.set(join(key.root,"bim-candidate-source-lturn-route-schedule-release.json"),source);files.set(join(key.root,"bim-candidate-source-lturn-route-schedule-outline.json"),parentBytes);
  const b=json({schema:"semio.bim.pages-browser-proof/v1",candidateSha256:key.candidatePin,...shared}),path=join(key.root,"browser.json");files.set(path,b);const scope={...key,browser:{path,pin:sha(b)}};
  const original=await publishVerifiedIfcScopeEvidenceV1(key,pointers,read,shared),extra=await makeExtra(key,shared,files);
  await expect(verifySelectedBimSourceScopeV1(scope,read,undefined,"lturn-route-schedule")).rejects.toThrow("Missing extended IFC checkpoint");
  await publishExtendedIfcScopeEvidenceV1({...key,reviewPin:extendedIfcReviewPinV1,runtime:shared},{original,...extra},read);
  await expect(verifySelectedBimSourceScopeV1(scope,read,undefined,"lturn-route-schedule")).resolves.toBeUndefined();
  files.set(join(key.root,"acceptance-lturn","ifc-lturn","ifc-lturn-result.json"),json({altered:true}));
  await expect(verifySelectedBimSourceScopeV1(scope,read,undefined,"lturn-route-schedule")).rejects.toThrow();
 } finally {await close();}
});

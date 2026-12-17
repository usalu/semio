/** 📸️ Host scheduler inputs remain on the broker's source when the component sources are frozen. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import {dirname,join,relative} from "node:path";
import {Database} from "bun:sqlite";
import { nativeBuildSchedulerInputRequestV1, nativeBuildSchedulerSelectionV1, requireNativeBuildSchedulerCompatibilityV1 } from "../../🟦️.ts";
import { ADMISSION_PROTOCOL_DIGEST_V1, requireAdmissionProtocolAtManifestV1, schedulerCargoSelectionV1 } from "../../../🎟️admission/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import scenarios from "./🔣️preflight.json" with { type: "json" };
import scenarioSchema from "./🧬️preflight.json" with { type: "json" };
const declare=(digest:string)=>`[package.metadata.semio.admission]\nprotocol = "${digest}"\n`,foreign=declare("0".repeat(64)),running=declare(ADMISSION_PROTOCOL_DIGEST_V1);

test("the scheduler selection retains host source and configuration", () => {
  for (const row of fixture.cases) expect(nativeBuildSchedulerSelectionV1(fixture.selected, row.options)).toEqual({ ...fixture.selected, cwd: row.cwd });
});

test("the spanning reader admits the same host selection and retains the host wrapper", () => {
  const control = {} as Parameters<typeof nativeBuildSchedulerInputRequestV1>[0]["control"];
  const environment = { SEMIO_BUILD_MODE: "prototype", SEMIO_UNIT_CACHE_WRAPPER: "/cache/host-wrapper" };
  const request = nativeBuildSchedulerInputRequestV1({ cwd: "/snap", originCwd: "/live", build: "/out/build", target: "/out/target", environment, control });
  expect(request.manifest).toBe(join("/live",relative(process.cwd(),schedulerCargoSelectionV1(false, "prototype").manifest)));
  expect(request.arguments[request.arguments.indexOf("--manifest-path")+1]).toBe(request.manifest);
  expect(request.cwd).toBe("/live");
  expect(request.arguments[request.arguments.indexOf("--profile") + 1]).toBe("prototype");
  expect(request.environment.SEMIO_UNIT_CACHE_WRAPPER).toBe(environment.SEMIO_UNIT_CACHE_WRAPPER);
});

test("the running broker matches its actual schema and rejects a different generation", () => {
  const selected = nativeBuildSchedulerSelectionV1(schedulerCargoSelectionV1(), { cwd: "/snap", originCwd: process.cwd() });
  expect(() => requireAdmissionProtocolAtManifestV1(selected.manifest)).not.toThrow();
  expect(() => requireAdmissionProtocolAtManifestV1(selected.manifest, () => foreign)).toThrow("running-broker-protocol-differs-from-selected-compiler");
});

test("schema drift fails before the emitter or at the retained late guard",()=>{
  expect(new Ajv().validate(scenarioSchema,scenarios)).toBe(true);
  const db=new Database(":memory:"),oracle=db.query("SELECT ?='same' AS emitter, ?='same' AND ?='same' AS admitted");
  for(const row of scenarios){
    let emitter=0,admitted=false,reads:string[]=[];const options={cwd:"/snapshot",originCwd:process.cwd(),environment:{SEMIO_BUILD_MODE:"release"}},read=(state:string)=>(path:string)=>{reads.push(path);return state==="same"?running:foreign;};
    try{const first=requireNativeBuildSchedulerCompatibilityV1(options,read(row.initial));emitter++;const second=requireNativeBuildSchedulerCompatibilityV1(options,read(row.later));expect(second).toEqual(first);admitted=true;}catch{}
    const expected=oracle.get(row.initial,row.initial,row.later) as {emitter:number;admitted:number};expect(emitter).toBe(expected.emitter);expect(admitted).toBe(Boolean(expected.admitted));expect(emitter).toBe(row.emitter);expect(admitted).toBe(row.admitted);
    expect(reads.length).toBe(emitter+1);if(reads.length===2)expect(reads[0]).toBe(reads[1]);
  }
  db.close();
});

test("an explicitly prepared scheduler uses the same cut for preflight, input admission and wrapper selection",()=>{
 const db=new Database(":memory:");
 try{
  const cwd=process.cwd(),cut=join(cwd,...fixture.preparedCut.root),live=schedulerCargoSelectionV1(false,"prototype"),manifest=join(cut,relative(cwd,live.manifest));
  const environment={SEMIO_BUILD_MODE:"prototype"},control={} as Parameters<typeof nativeBuildSchedulerInputRequestV1>[0]["control"];
  const options={cwd:cut,originCwd:join(cwd,"original-workspace"),schedulerFromPreparedCut:true as const,environment};
  const read=(path:string)=>path===manifest?running:"";
  const first=requireNativeBuildSchedulerCompatibilityV1(options,read),request=nativeBuildSchedulerInputRequestV1({...options,build:join(cwd,"out","build"),target:join(cwd,"out","target"),control}),late=requireNativeBuildSchedulerCompatibilityV1(options,read);
  const views=[first,request,late].map(view=>[view.manifest,view.cwd,"arguments" in view?view.arguments:view.args]);
  const independent=db.query("SELECT count(*) AS matching FROM json_each(?1) AS view WHERE json_extract(view.value,'$[0]')=?2 AND json_extract(view.value,'$[1]')=?3 AND EXISTS (SELECT 1 FROM json_each(json_extract(view.value,'$[2]')) a JOIN json_each(json_extract(view.value,'$[2]')) b ON b.key=a.key+1 WHERE a.value='--manifest-path' AND b.value=?2)").get(JSON.stringify(views),manifest,cut);
  expect(independent).toEqual({matching:fixture.preparedCut.matchingViews});
  expect(()=>requireNativeBuildSchedulerCompatibilityV1(options,()=>foreign)).toThrow("running-broker-protocol-differs-from-selected-compiler");
  expect(()=>nativeBuildSchedulerSelectionV1({...live,manifest:join(cwd,"foreign","Cargo.toml")},options)).toThrow("must project");
  expect(()=>nativeBuildSchedulerSelectionV1({...live,args:[...live.args,"--manifest-path",live.manifest]},options)).toThrow("Exact scheduler manifest argument");
 }finally{db.close();}
});

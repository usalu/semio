/** 📸️ Host scheduler inputs remain on the broker's source when the component sources are frozen. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import { nativeBuildSchedulerInputRequestV1, nativeBuildSchedulerSelectionV1, requireNativeBuildSchedulerCompatibilityV1 } from "../../🟦️.ts";
import { requireAdmissionSchemaAtManifestV1, schedulerCargoSelectionV1 } from "../../../🎟️admission/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import scenarios from "./🔣️preflight.json" with { type: "json" };
import scenarioSchema from "./🧬️preflight.json" with { type: "json" };
import admissionSchema from "../../../🎟️admission/🧬️schema/🔣️.json" with { type: "json" };

test("the scheduler selection retains host source and configuration", () => {
  for (const row of fixture.cases) expect(nativeBuildSchedulerSelectionV1(fixture.selected, row.options)).toEqual({ ...fixture.selected, cwd: row.cwd });
});

test("the spanning reader admits the same host selection and retains the host wrapper", () => {
  const control = {} as Parameters<typeof nativeBuildSchedulerInputRequestV1>[0]["control"];
  const environment = { SEMIO_BUILD_MODE: "prototype", SEMIO_UNIT_CACHE_WRAPPER: "/cache/host-wrapper" };
  const request = nativeBuildSchedulerInputRequestV1({ cwd: "/snap", originCwd: "/live", build: "/out/build", target: "/out/target", environment, control });
  expect(request.manifest).toBe(schedulerCargoSelectionV1(false, "prototype").manifest);
  expect(request.cwd).toBe("/live");
  expect(request.arguments[request.arguments.indexOf("--profile") + 1]).toBe("prototype");
  expect(request.environment.SEMIO_UNIT_CACHE_WRAPPER).toBe(environment.SEMIO_UNIT_CACHE_WRAPPER);
});

test("the running broker matches its actual schema and rejects a different generation", () => {
  const selected = nativeBuildSchedulerSelectionV1(schedulerCargoSelectionV1(), { cwd: "/snap", originCwd: process.cwd() });
  expect(() => requireAdmissionSchemaAtManifestV1(selected.manifest)).not.toThrow();
  expect(() => requireAdmissionSchemaAtManifestV1(selected.manifest, () => "{}")).toThrow("Running broker schema differs");
});

test("schema drift fails before the emitter or at the retained late guard",()=>{
  expect(new Ajv().validate(scenarioSchema,scenarios)).toBe(true);
  const db=new Database(":memory:"),oracle=db.query("SELECT ?='same' AS emitter, ?='same' AND ?='same' AS admitted");
  for(const row of scenarios){
    let emitter=0,admitted=false,reads:string[]=[];const options={cwd:"/snapshot",originCwd:process.cwd(),environment:{SEMIO_BUILD_MODE:"release"}},read=(state:string)=>(path:string)=>{reads.push(path);return state==="same"?JSON.stringify(admissionSchema):"{}";};
    try{const first=requireNativeBuildSchedulerCompatibilityV1(options,read(row.initial));emitter++;const second=requireNativeBuildSchedulerCompatibilityV1(options,read(row.later));expect(second).toEqual(first);admitted=true;}catch{}
    const expected=oracle.get(row.initial,row.initial,row.later) as {emitter:number;admitted:number};expect(emitter).toBe(expected.emitter);expect(admitted).toBe(Boolean(expected.admitted));expect(emitter).toBe(row.emitter);expect(admitted).toBe(row.admitted);
    expect(reads.length).toBe(emitter+1);if(reads.length===2)expect(reads[0]).toBe(reads[1]);
  }
  db.close();
});

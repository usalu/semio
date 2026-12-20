import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { nativeBuildSchedulerInputRequestV1, requireNativeBuildSchedulerCompatibilityV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { ADMISSION_PROTOCOL_DIGEST_V1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import fixture from "./scheduler-cut.json" with { type: "json" };

test("component scheduler retains separate scheduler and product sources", () => {
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:2}}},fixture)).toBe(true);
 const db=new Database(":memory:");
 try { for(const row of fixture.cases){
  const options={cwd:"/product",originCwd:"/repo",...(row.prepared?{schedulerFromPreparedCut:true as const}:{}),environment:{SEMIO_BUILD_MODE:"release"}};
  const read=()=>`[package.metadata.semio.admission]\nprotocol = "${ADMISSION_PROTOCOL_DIGEST_V1}"\n`;
  const checked=requireNativeBuildSchedulerCompatibilityV1(options,read);
  const request=nativeBuildSchedulerInputRequestV1({...options,build:"/build",target:"/target",control:{} as never});
  const expected=db.query("select case when ? then '/product' else '/repo' end as root").get(row.prepared) as {root:string};
  expect(expected.root).toBe(row.expectedRoot);expect(checked.cwd).toBe(expected.root);expect(request.cwd).toBe(expected.root);
  expect(request.manifest).toBe(checked.manifest);expect(request.arguments[request.arguments.indexOf("--manifest-path")+1]).toBe(checked.manifest);
 }} finally {db.close();}
});

test("a refused scheduler cut cannot fall back to the product cut",()=>{
 const paths:string[]=[];const options={cwd:"/product",originCwd:"/repo",schedulerFromPreparedCut:true as const,environment:{SEMIO_BUILD_MODE:"release"}};
 expect(()=>requireNativeBuildSchedulerCompatibilityV1(options,path=>{paths.push(path);return `[package.metadata.semio.admission]\nprotocol = "${"0".repeat(64)}"\n`;})).toThrow("running-broker-protocol-differs-from-selected-compiler");
 expect(paths).toHaveLength(1);expect(paths[0]).toStartWith("/product/");
});

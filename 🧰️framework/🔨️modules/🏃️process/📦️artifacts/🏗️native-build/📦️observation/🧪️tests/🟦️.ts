import {test,expect} from "bun:test";
import Ajv from "ajv";
import {resolve as oracleResolve} from "pathe";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cargoObservationOutputV1,cargoObservationAttemptsV1} from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import vectors from "./🧫️fixtures/🔣️.json";
test("immutable compiler observation output stays inside its explicit owner",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 for(const row of vectors.vectors){const input={version:1,directory:row.directory};if(row.accepted){expect(validate(input)).toBe(true);expect(cargoObservationOutputV1(input,vectors.buildDirectory)).toBe(oracleResolve(row.directory));}else expect(()=>cargoObservationOutputV1(input,vectors.buildDirectory)).toThrow();}
 for(const value of [{directory:"/compiler/semio-cargo-observations/x"},{version:1,directory:"/compiler/semio-cargo-observations/x",extra:true}]){expect(validate(value)).toBe(false);expect(()=>cargoObservationOutputV1(value,vectors.buildDirectory)).toThrow();}
});


test("repeated compiler captures receive distinct owned observations without weakening stale-output refusal",()=>{
 let cursor=1;const first={version:1 as const,directory:`${vectors.buildDirectory}/semio-cargo-observations/${vectors.retryIdentities[0]}`},next=cargoObservationAttemptsV1(first,()=>({version:1 as const,directory:`${vectors.buildDirectory}/semio-cargo-observations/${vectors.retryIdentities[cursor++]}`}));
 const actual=vectors.retryIdentities.map(()=>next());
 expect(actual.map(value=>cargoObservationOutputV1(value,vectors.buildDirectory))).toEqual(vectors.retryIdentities.map(identity=>oracleResolve(vectors.buildDirectory,"semio-cargo-observations",identity)));
 const fixed=cargoObservationAttemptsV1(first);expect(fixed()).toEqual(first);expect(fixed()).toEqual(first);
 expect(()=>cargoObservationOutputV1({version:1,directory:"/foreign/stale"},vectors.buildDirectory)).toThrow();
});


test("a renewed observation leaves an existing capture untouched",()=>{
 const root=mkdtempSync(join(tmpdir(),"cargo-observation-"));
 try{
  const old=join(root,"semio-cargo-observations",vectors.retryIdentities[0]!);mkdirSync(old,{recursive:true});writeFileSync(join(old,"receipt"),"preserve");
  const initial={version:1 as const,directory:old},fresh={version:1 as const,directory:join(root,"semio-cargo-observations",vectors.retryIdentities[1]!)},next=cargoObservationAttemptsV1(initial,()=>fresh);
  expect(()=>cargoObservationOutputV1(next(),root)).toThrow("must be fresh");
  expect(cargoObservationOutputV1(next(),root)).toBe(oracleResolve(fresh.directory));
  expect(readFileSync(join(old,"receipt"),"utf8")).toBe("preserve");
 }finally{rmSync(root,{recursive:true,force:true});}
});

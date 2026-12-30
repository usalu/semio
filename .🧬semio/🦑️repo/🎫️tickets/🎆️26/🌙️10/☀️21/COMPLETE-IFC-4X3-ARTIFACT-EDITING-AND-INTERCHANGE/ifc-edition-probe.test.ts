import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-edition-probe.schema.json";
import vectors from "./ifc-edition-probe-cases.json";
import {probeIfcEdition} from "./ifc-edition-probe.ts";
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),edition=await import(pathToFileURL(resolve(proto,"edition.ts")).href);
test("chunked edition probing matches the owned header grammar",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true);
 for(const name of vectors.editions){
  const source=edition.createBlankIfc(name,new Date("2026-01-01T00:00:00Z"));
  const complex=source.replace("HEADER;","HEADER;/*"+"x".repeat(vectors.commentBytes)+"*/").replace("model.ifc","m''odel.ifc");
  const blob=new Blob([complex]);const progress:number[]=[];
  expect(await probeIfcEdition(blob,edition.detectIfcEdition,{progress:completed=>progress.push(completed)})).toBe(name);
  expect(edition.detectIfcEdition(complex)).toBe(name);expect(progress.length).toBeGreaterThan(1);expect(await blob.text()).toBe(complex);
 }
});
test("malformed headers refuse like the owned parser",async()=>{
 const source=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z"));
 const examples={"missing-schema":source.replace(/FILE_SCHEMA\([^;]*;/u,""),"ambiguous-schema":source.replace("('IFC4')","('IFC4','IFC2X3')"),"unterminated-comment":source.replace("HEADER;","HEADER;/*oops"),"malformed-string":source.replace("'model.ifc'","'unterminated")};
 for(const key of vectors.invalid){const text=examples[key as keyof typeof examples];let expected="",actual="";try{edition.detectIfcEdition(text);}catch(error){expected=(error as Error).message;}try{await probeIfcEdition(new Blob([text]),edition.detectIfcEdition,{});}catch(error){actual=(error as Error).message;}expect(expected.length).toBeGreaterThan(0);expect(actual).toBe(expected);}
});
test("progress cancellation stops before returning an edition",async()=>{
 const source=edition.createBlankIfc("IFC2X3",new Date("2026-01-01T00:00:00Z")).replace("HEADER;","HEADER;/*"+"x".repeat(vectors.commentBytes)+"*/"),controller=new AbortController();let events=0;
 await expect(probeIfcEdition(new Blob([source]),edition.detectIfcEdition,{signal:controller.signal,progress:()=>{events++;controller.abort();}})).rejects.toThrow();expect(events).toBe(1);
});

test("UTF-8 boundary and STEP string escapes keep exact header classification",async()=>{
 let source=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z")).replace("model.ifc","m💠odel.ifc");
 const offset=Buffer.byteLength(source.slice(0,source.indexOf("💠"))),padding=65535-offset-4;
 source=source.replace("HEADER;","HEADER;/*"+"a".repeat(padding)+"*/");
 expect(Buffer.byteLength(source.slice(0,source.indexOf("💠")))).toBe(65535);
 expect(await probeIfcEdition(new Blob([source]),edition.detectIfcEdition,{})).toBe("IFC4");
 expect(edition.detectIfcEdition(source)).toBe("IFC4");
});
test("early header does not consume the large body",async()=>{
 const source=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z"))+"x".repeat(5000000),progress:number[]=[];
 expect(await probeIfcEdition(new Blob([source]),edition.detectIfcEdition,{progress:value=>progress.push(value)})).toBe("IFC4");
 expect(progress).toEqual([65536]);
});
test("strict UTF-8 failure and existing work limit are preserved",async()=>{
 const source=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z")),bytes=Buffer.from(source),at=bytes.indexOf("model.ifc");
 const invalid=Buffer.concat([bytes.subarray(0,at),Buffer.from([255]),bytes.subarray(at)]);
 await expect(probeIfcEdition(new Blob([invalid]),edition.detectIfcEdition,{})).rejects.toMatchObject({name:"IfcProbeEncodingError"});
 const huge=source.replace("HEADER;","HEADER;/*"+"x".repeat(1000100)+"*/");
 expect(()=>edition.detectIfcEdition(huge)).toThrow("part21: work limit");
 await expect(probeIfcEdition(new Blob([huge]),edition.detectIfcEdition,{})).rejects.toThrow("part21: work limit");
});

test("header tokens and directives spanning the initial prefix retain parity",async()=>{
 const raw=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z")).replace("model.ifc","A\\X2\\00E9\\X0\\B'')C");
 for(const token of ["FILE_DESCRIPTION","FILE_NAME","A\\X2","FILE_SCHEMA","ENDSEC"]){
  for(const delta of [0,1,3,7,12]){
   const target=raw.indexOf(token);expect(target).toBeGreaterThan(-1);
   const padded=raw.replace("HEADER;","HEADER;/*"+"p".repeat(65535-Buffer.byteLength(raw.slice(0,target))-4-delta)+"*/");
   const expected=edition.detectIfcEdition(padded),progress:number[]=[];
   expect(await probeIfcEdition(new Blob([padded]),edition.detectIfcEdition,{progress:value=>progress.push(value)})).toBe(expected);
   expect(progress.reduce((a,b)=>a+b,0)).toBeLessThanOrEqual(2*Buffer.byteLength(padded));
  }
 }
});

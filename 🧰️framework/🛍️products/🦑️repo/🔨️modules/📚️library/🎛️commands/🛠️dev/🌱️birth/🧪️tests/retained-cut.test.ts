import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import * as playgroundRequest from "../📨️playground-request/🟦️.ts";
const {rootDevPlaygroundRequestV1}=playgroundRequest;
import fixture from "./🔣️retained-cut.json" with {type:"json"};
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("declared variants may request an exact retained source digest",()=>{
 const db=new Database(":memory:");try{for(const row of fixture){const digest=row.flag.slice("--source-cut=".length),oracle=db.query("select ?1 in ('generation3d','gis2d','bim','bitmap','grid2d','wfc2d','grid3d','wfc3d') and length(?2)=64 and ?2 not glob '*[^0-9a-f]*' accepted").get(row.variant,digest) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);const request=rootDevPlaygroundRequestV1(["dev","playground",row.variant,"react","prototype",row.flag]);expect(Boolean(request)).toBe(row.accepted);if(request)expect(request.sourceCutDigest).toBe(digest);}}finally{db.close();}
});

test("XLSX accepts a pinned emitter only on its exact fresh React cut",()=>{
 const pin=["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":");
 const ajv=new Ajv({strict:false});
 const validate=ajv.compile({...schema.$defs.PlaygroundRequest,$defs:schema.$defs});
 const rows=[
  {renderer:"react",profile:"prototype",tail:["--source-cut"],accepted:true},
  {renderer:"wgpu",profile:"prototype",tail:["--source-cut"],accepted:false},
  {renderer:"native",profile:"prototype",tail:["--source-cut"],accepted:false},
  {renderer:"react",profile:"release",tail:["--source-cut"],accepted:false},
  {renderer:"react",profile:"prototype",tail:[`--source-cut=${"a".repeat(64)}`],accepted:false},
  {renderer:"react",profile:"prototype",tail:["--source-cut=gis"],accepted:false},
 ];
 const db=new Database(":memory:");try{for(const row of rows){
  const argv=["dev","playground","stdio-xlsx",row.renderer,row.profile,"--published-emitter",pin,...row.tail];
  const oracle=db.query("select ?1='react' and ?2='prototype' and ?3='--source-cut' accepted").get(row.renderer,row.profile,row.tail[0]) as {accepted:number};
  expect(Boolean(oracle.accepted)).toBe(row.accepted);
  expect(Boolean(rootDevPlaygroundRequestV1(argv))).toBe(row.accepted);
  const request={variant:"stdio-xlsx",renderer:row.renderer,profile:row.profile,publishedEmitter:pin,sourceCut:true,...row.tail[0].startsWith("--source-cut=")?(row.tail[0]==="--source-cut=gis"?{sourceCutComponent:"gis"}:{sourceCutDigest:"a".repeat(64)}):{}};
  expect(validate(request)).toBe(row.accepted);
 }}finally{db.close();}
});

import processRetained from "./process-retained.json" with {type:"json"};
test("Process3D exact retained cut follows independent SQLite admission",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest),pin=["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":");
 try{for(const row of processRetained.cases){
  const oracle=db.query("select ?1='react' and ?2='prototype' and length(?3)=64 and ?3 not glob '*[^0-9a-f]*' and ?4 is null accepted").get(row.renderer,row.profile,row.digest,row.option??null) as {accepted:number};
  const expected=Boolean(oracle.accepted),request={variant:"process3d",renderer:row.renderer,profile:row.profile,sourceCut:true,sourceCutDigest:row.digest,...row.option==="serve-existing"?{serveExisting:true}:row.option==="fresh-lane"?{freshLane:true}:row.option==="published-emitter"?{publishedEmitter:pin}:{}};
  expect(expected,row.name).toBe(row.accepted);expect(Boolean(validate(request)),row.name).toBe(expected);
  const flags=row.option===undefined?[]:row.option==="published-emitter"?["--published-emitter",pin]:["--"+row.option];
  const actual=rootDevPlaygroundRequestV1(["dev","playground","process3d",row.renderer,row.profile,...flags,"--source-cut="+row.digest]);
  expect(Boolean(actual),row.name).toBe(expected);if(actual)expect(actual.sourceCutDigest).toBe(row.digest);
 }}finally{db.close();}
});

import raster from "./🔣️raster-cut.json" with {type:"json"};

test("Raster held cuts match the independent SQLite request law",()=>{
 const db=new Database(":memory:");try{for(const row of raster.cases){const a=row.argv,tail=a.slice(5),flag=tail.at(-1)??"",digest=flag.startsWith("--source-cut=")?flag.slice(13):undefined,emitter=tail[0]==="--published-emitter"?tail[1]:undefined;const oracle=db.query("select ?1 in ('react','wgpu') and ?2='prototype' and (?3='--source-cut' or (substr(?3,1,13)='--source-cut=' and length(substr(?3,14))=64 and substr(?3,14) not glob '*[^0-9a-f]*')) and ?4=0 and (?5=0 or ?1='react') as valid").get(a[3],a[4],flag,Number(tail.includes("--fresh-lane")),Number(emitter!==undefined)) as {valid:number};expect(Boolean(oracle.valid),a.join(" " )).toBe(row.valid);const request=rootDevPlaygroundRequestV1(a);expect(Boolean(request),a.join(" " )).toBe(row.valid);if(request&&digest)expect(request.sourceCutDigest).toBe(digest);}}finally{db.close();}
});

import cadPins from "./cad-pinned.json" with {type:"json"};
test("the prepared child strips only the retained CAD emitter pin",()=>{
 const pin=["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":"),db=new Database(":memory:");
 try{for(const row of cadPins.cases.filter(row=>row.accepted)){
  const flag=row.cut==="digest"?"--source-cut="+"d".repeat(64):"--source-cut";
  const original=["dev","playground",row.variant,row.renderer,row.profile,"--published-emitter",pin,flag];
  const oracle=Boolean(db.query("select ?='cad' and ?='digest'").values(row.variant,row.cut)[0]?.[0]);
  const child=playgroundRequest.rootDevPlaygroundPreparedChildV1(original);
  expect(child).toEqual(oracle?[...original.slice(0,5),flag]:undefined);
  if(child)expect(rootDevPlaygroundRequestV1(child)?.sourceCutDigest).toBe("d".repeat(64));
 }}
 finally{db.close();}
});
test("CAD published emitter requires its exact retained prototype cut",()=>{const pin=["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":"),db=new Database(":memory:");try{for(const row of cadPins.cases){const flag=row.cut==="digest"?"--source-cut="+"d".repeat(64):"--source-cut",actual=rootDevPlaygroundRequestV1(["dev","playground",row.variant,row.renderer,row.profile,"--published-emitter",pin,flag]),oracle=db.query("select ?=\"react\" and ?=\"prototype\" and ((?=\"cad\" and ?=\"digest\") or ?=\"raster\") ok").get(row.renderer,row.profile,row.variant,row.cut,row.variant) as {ok:number};expect(Boolean(actual)).toBe(Boolean(oracle.ok));expect(Boolean(actual)).toBe(row.accepted);}}finally{db.close();}});

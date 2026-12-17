import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./gis3d-cut.json" with {type:"json"};
import bare from "./gis3d-bare.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import {preparedRendererRequestV1,preparedRendererRowsV1} from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts";

test("retained GIS3D selects the exact authorized renderer closure",()=>{
 const schema={type:"array",minItems:4,items:{type:"object",additionalProperties:false,required:["renderer","profile","digest","valid"],properties:{renderer:{type:"string"},profile:{type:"string"},digest:{type:"string"},valid:{type:"boolean"}}}};expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{for(const row of fixture){const oracle=db.query("select ?1='react' and ?2='prototype' and length(?3)=64 and ?3 not glob '*[^0-9a-f]*' as valid").get(row.renderer,row.profile,row.digest) as {valid:number};expect(!!oracle.valid).toBe(row.valid);const request=rootDevPlaygroundRequestV1(["dev","playground","gis3d",row.renderer,row.profile,"--source-cut="+row.digest]);expect(!!request).toBe(row.valid);if(request)expect(preparedRendererRequestV1(request)).toBe(true);}expect(preparedRendererRequestV1({variant:"gis3d",renderer:"wgpu",profile:"prototype",sourceCut:true})).toBe(false);expect(preparedRendererRowsV1("gis3d").map(row=>row.id)).toEqual(["surface","editor","graph"]);}finally{db.close()}
});

test("bare GIS3D source cut admits only its prepared renderer route",()=>{
 const db=new Database(":memory:");try{for(const row of bare){const oracle=db.query("select ?1='react' and ?2='prototype' as valid").get(row.renderer,row.profile) as {valid:number};const request=rootDevPlaygroundRequestV1(["dev","playground","gis3d",row.renderer,row.profile,"--source-cut"]);expect(!!oracle.valid).toBe(row.valid);expect(!!request).toBe(row.valid);if(request)expect(preparedRendererRequestV1(request)).toBe(true);}}finally{db.close()}
});

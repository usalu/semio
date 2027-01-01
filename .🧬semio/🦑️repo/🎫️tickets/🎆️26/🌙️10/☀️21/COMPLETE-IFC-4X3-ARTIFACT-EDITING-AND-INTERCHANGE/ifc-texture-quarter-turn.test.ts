/** 🧪 Authored raw quarter-turn proof compared with independent Three.js matrices. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname} from "node:path";
import Ajv from "ajv";
import {Matrix3,Vector2} from "three";
import {quarterTurnSourcePath,quarterTurnTextureUpdates} from "./ifc-texture-quarter-turn-overlay";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture";
import cases from "./ifc-texture-quarter-turn-cases.json";
import schema from "./ifc-texture-quarter-turn-cases.schema.json";
const body=quarterTurnTextureUpdates.get(quarterTurnSourcePath)!;
plugin({name:"quarter-turn-source",setup(build){build.onLoad({filter:/[/\\]texture-compose[.]ts$/u},()=>({contents:body,loader:"ts",resolveDir:dirname(quarterTurnSourcePath)}))}});
const {composeIfcTextureFromOwnedStep}=await import(quarterTurnSourcePath);
const original=(await makeIfcTexturePreviewFixture({preserveTransform:true})).toString();
const plain=(await makeIfcTexturePreviewFixture()).toString();
const change=(text:string,pattern:RegExp,after:string)=>{expect((text.match(pattern)??[]).length).toBe(1);return text.replace(pattern,()=>after)};
test("source-backed quarter turns retain exact IFC axes and independently rotate unwrapped UVs",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const baseline=(await composeIfcTextureFromOwnedStep(plain,48n,51n)).artifact!;expect(baseline).toBeDefined();
 const identity=change(original,/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,1.);");expect((await composeIfcTextureFromOwnedStep(identity,48n,51n)).artifact!.cornerUV).toEqual(baseline.cornerUV);
 for(const row of cases){
  let s=change(original,/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,#900001,#60,2.);");
  s=change(s,/^#59\s*=.*;$/mu,`#59=IFCDIRECTION((${row.axis1}));\n#900001=IFCDIRECTION((${row.axis2}));`);
  const result=await composeIfcTextureFromOwnedStep(s,48n,51n,{},true);
  if(!row.admit){expect(result.artifact).toBeUndefined();expect(result.diagnostics.map((x:any)=>x.code)).toContain("texture.transform-unsupported");continue}
  expect(result.artifact).toBeDefined();const matrices=[new Matrix3().set(0,-2,0,2,0,0,0,0,1),new Matrix3().set(-2,0,0,0,-2,0,0,0,1),new Matrix3().set(0,2,0,-2,0,0,0,0,1)];
  const expected=baseline.cornerUV.map(([u,v]:number[])=>new Vector2(u,v).applyMatrix3(matrices[row.turn-1]!).toArray().map(x=>Object.is(x,-0)?0:x));
  expect(result.artifact!.cornerUV.map((uv:number[])=>uv.map(x=>Object.is(x,-0)?0:x))).toEqual(expected);
  const nonrepeat=change(s,/^#57\s*=\s*IFCPIXELTEXTURE\(\.T\.,/mu,"#57=IFCPIXELTEXTURE(.F.,");expect((await composeIfcTextureFromOwnedStep(nonrepeat,48n,51n,{},true)).artifact).toBeUndefined();
  expect((await composeIfcTextureFromOwnedStep(s,48n,51n,{},false)).artifact).toBeUndefined();
  const omitted=change(s,/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,2.);");expect((await composeIfcTextureFromOwnedStep(omitted,48n,51n,{},true)).artifact).toBeUndefined();
  const translated=change(s,/^#60\s*=.*;$/mu,"#60=IFCCARTESIANPOINT((0.,1.E-400));");expect((await composeIfcTextureFromOwnedStep(translated,48n,51n,{},true)).artifact).toBeUndefined();
 }
});

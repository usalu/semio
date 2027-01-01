/** 🖼️ Checks authored identity texture transforms without using rounded decimal evidence. */
import { expect,test } from "bun:test";
import { makeIfcTexturePreviewFixture } from "./ifc-texture-preview-fixture.ts";
import { installTextureIdentityOverlay } from "./ifc-texture-identity-overlay.ts";
import vector from "./ifc-texture-identity-cases.json";

const { composeIfcTextureFromOwnedStep, makeIfcTextureSourceComposer } = await installTextureIdentityOverlay();
const plain=await makeIfcTexturePreviewFixture();
const source=(await makeIfcTexturePreviewFixture({preserveTransform:true})).toString("utf8");
const once=(text:string,pattern:RegExp,body:string)=>{
  if(!pattern.test(text))throw Error("texture fixture statement missing");
  return text.replace(pattern,()=>body);
};

test("source-owned identity composition matches the absent-transform texture payload",async()=>{
  const baseline=await composeIfcTextureFromOwnedStep(plain.toString("utf8"),48n,51n);
  expect(baseline.artifact).toBeDefined();
  for(const entry of vector.cases){
    let text=once(source,/^#58\s*=.*;$/mu,`#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(${entry.axes},#60,${entry.scale});`);
    text=once(text,/^#59\s*=.*;$/mu,`#59=IFCDIRECTION((${entry.axis1}));\n#900001=IFCDIRECTION((${entry.axis2}));`);
    text=once(text,/^#60\s*=.*;$/mu,`#60=IFCCARTESIANPOINT((${entry.origin}));`);
    const value=await composeIfcTextureFromOwnedStep(text,48n,51n);
    if(entry.admitted) expect(value).toEqual(baseline);
    else {
      expect(value.artifact).toBeUndefined();
      expect(value.diagnostics.map(item=>item.code)).toContain("texture.transform-unsupported");
    }
  }
});

test("WebIFC independently retains the placed identity texture and all indexed corners",async()=>{
  const {createRequire}=await import("node:module");
  const {readFile}=await import("node:fs/promises");
  const {resolve}=await import("node:path");
  const {PNG}=await import("pngjs");
  const {assertWebIfcIntegrityV1}=await import("./native-source-webifc-integrity.ts");
  const {default:lock}=await import("./ifc-webifc-oracle-lock.json");
  const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
  for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
  const {IfcAPI}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
  const api=new IfcAPI();await api.Init();
  let model:number|undefined;
  try{
    const fixture=once((await makeIfcTexturePreviewFixture({preserveTransform:true,placed:true})).toString("utf8"),/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,1.);");
    const result=await composeIfcTextureFromOwnedStep(fixture,48n,51n);
    const payload=result.artifact as {rgba:Uint8Array;positionIndices:number[];cornerUV:number[][]};
    expect(payload).toBeDefined();
    model=api.OpenModel(new TextEncoder().encode(fixture));
    expect(api.GetModelSchema(model)).toBe("IFC4X3_ADD2");
    const geometry=api.GetRawLineData(model,48).arguments,map=api.GetRawLineData(model,51).arguments;
    const coordinates=api.GetRawLineData(model,53).arguments[0],texture=api.GetRawLineData(model,57).arguments;
    const operator=api.GetRawLineData(model,58).arguments,origin=api.GetRawLineData(model,60).arguments[0];
    const type=api.GetLine(model,58);
    expect(type.constructor.name.toUpperCase()).toBe("IFCCARTESIANTRANSFORMATIONOPERATOR2D");
    expect([texture[3].value,operator[0].value,operator[2].value,Number(operator[3].value)]).toEqual([58,59,60,1]);
    expect(origin.map((value:{value:string})=>Number(value.value))).toEqual([0,0]);
    const image=new PNG({width:2,height:2});
    image.data=Buffer.from(texture[8].flatMap((pixel:{value:string})=>[...Buffer.from(pixel.value.slice(1),"hex")]));
    expect([...PNG.sync.read(PNG.sync.write(image)).data]).toEqual([...payload.rgba]);
    expect(geometry[3].flat().map((index:{value:number})=>index.value-1)).toEqual(payload.positionIndices);
    expect(map[3].flat().map((index:{value:number})=>coordinates[index.value-1].map((uv:{value:string})=>Number(uv.value)))).toEqual(payload.cornerUV);
    const meshes=api.GetFlatMesh(model,1001).geometries;
    expect(meshes.size()).toBe(1);
    const mesh=api.GetGeometry(model,meshes.get(0).geometryExpressID);
    try{expect(mesh.GetIndexDataSize()/3).toBe(2);}finally{mesh.delete();}
  }finally{if(model!==undefined)api.CloseModel(model);api.Dispose();}
});

test("canonical zero-origin uniform scale preserves bindings and produces repeatable corner UVs",async()=>{
  const {Vector2}=await import("three");
  const scaled=once(source,/^#53\s*=.*;$/mu,"#53=IFCTEXTUREVERTEXLIST(((0.,0.),(0.026,0.),(0.,0.033),(0.026,0.033)));");
  const options=await composeIfcTextureFromOwnedStep(scaled,48n,51n,{},true);
  const payload=options.artifact as {rgba:Uint8Array;positionIndices:number[];cornerUV:number[][];repeatS:boolean;repeatT:boolean};
  const neutral=(await composeIfcTextureFromOwnedStep(plain.toString("utf8"),48n,51n)).artifact as typeof payload;
  expect(payload).toBeDefined();
  expect([...payload.rgba]).toEqual([...neutral.rgba]);
  expect(payload.positionIndices).toEqual(neutral.positionIndices);
  const coordinates=[[0,0],[0.026,0],[0,0.033],[0.026,0.033]];
  const vector=([s,t]:number[])=>new Vector2(s,t).multiplyScalar(48).toArray();
  expect(payload.cornerUV).toEqual([0,1,3,0,3,2].map(index=>vector(coordinates[index]!)));
  expect([payload.repeatS,payload.repeatT]).toEqual([true,true]);

  const clamped=once(scaled,/^#57\s*=\s*IFCPIXELTEXTURE\(\.T\.,/mu,"#57=IFCPIXELTEXTURE(.F.,");
  const refusal=await composeIfcTextureFromOwnedStep(clamped,48n,51n,{},true);
  expect(refusal.artifact).toBeUndefined();
  expect(refusal.diagnostics.map(item=>item.code)).toContain("texture.transform-unsupported");
});

test("a current graph's transform batch is lazy and refuses mismatched source",async()=>{
  const io="../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io";
  const {parseIfc4x3Step}=await import(io+"/step.ts");
  const {IfcGeometryGraph}=await import(io+"/geometry.ts");
  const unit=once(source,/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,1.);");
  const other=once(source,/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,2.);");
  const graph=(await IfcGeometryGraph.capture(await parseIfc4x3Step(unit))).artifact!;
  let reads=0;
  const valid=await makeIfcTextureSourceComposer(graph,[51n,51n],async()=>{reads++;return unit},undefined,true);
  expect((await valid(48n,51n)).artifact).toBeDefined();
  expect((await valid(48n,51n)).artifact).toBeDefined();
  expect(reads).toBe(1);
  const staged=await makeIfcTextureSourceComposer(graph,[51n],unit,undefined,true,new Set([60n]));
  expect((await staged(48n,51n)).diagnostics.map(item=>item.code)).toContain("texture.transform-unsupported");
  const unrelated=await makeIfcTextureSourceComposer(graph,[51n],unit,undefined,true,new Set([1005n]));
  expect((await unrelated(48n,51n)).artifact).toBeDefined();
  const mismatch=await makeIfcTextureSourceComposer(graph,[51n],other,undefined,true);
  expect((await mismatch(48n,51n)).diagnostics.map(item=>item.code)).toContain("texture.transform-unsupported");
  const none=await makeIfcTextureSourceComposer(graph,[],async()=>{throw Error("unnecessary source lookup")});
  expect((await none(48n,51n)).diagnostics.map(item=>item.code)).toContain("texture.transform-unsupported");
});

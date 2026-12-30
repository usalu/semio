import {expect,test} from 'bun:test';
import {ShapeUtils,Vector2,Vector3} from 'three';
import {resolve} from 'node:path';
import {dimensions,text,reflected} from './ifc-t-profile-fixture.ts';
import cases from './ifc-t-profile-cases.json';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io');
const {parseIfc4x3Step}=await import(resolve(root,'step.ts')),{extractIfc4x3Triangles}=await import(resolve(root,'geometry.ts')),{previewIfc4x3Type}=await import(resolve(root,'type-preview.ts'));
const outline=cases.outline,area=Math.abs(ShapeUtils.area(outline.map(([x,y])=>new Vector2(x,y))));
const volume=(m:any)=>{let v=0;for(let i=0;i<m.indices.length;i+=3){const [a,b,c]=m.indices.slice(i,i+3).map((j:number)=>new Vector3(...m.positions[j]));v+=a.dot(b.clone().cross(c))/6;}return v;};
test('placed and mapped T-section have correct outline, watertight winding and source',async()=>{const snap=await parseIfc4x3Step(text),before=structuredClone(snap),placed=await extractIfc4x3Triangles(snap),typed=await previewIfc4x3Type(snap,111n),a=placed.artifact?.find(x=>x.entityId===13n&&x.productId===16n),b=typed.artifact?.[0];expect(a).toBeDefined();expect(b).toBeDefined();expect(volume(a)).toBeCloseTo(area*3,8);expect(volume(b)).toBeCloseTo(area*3,8);for(const [x,y] of outline)expect(a!.positions.slice(0,8).some(p=>p[0]===x&&p[1]===y)).toBe(true);const edges=new Map<string,number>();for(let i=0;i<a!.indices.length;i+=3)for(const [x,y] of [[a!.indices[i],a!.indices[i+1]],[a!.indices[i+1],a!.indices[i+2]],[a!.indices[i+2],a!.indices[i]]]){const k=[x,y].sort((a,b)=>a-b).join(':');edges.set(k,(edges.get(k)??0)+(x<y?1:-1));}expect([...edges.values()].every(x=>x===0)).toBe(true);expect(snap).toEqual(before);});
test('mapped nonuniform reflection and reverse oblique sweep retain orientation',async()=>{const a=await previewIfc4x3Type(await parseIfc4x3Step(reflected),111n);expect(a.artifact).toHaveLength(1);expect(volume(a.artifact![0])).toBeCloseTo(area*3,8);expect(a.artifact![0]!.positions.some(p=>p[0]===2&&p[1]===.75)).toBe(true);const source=text.replace('#11=IFCAXIS2PLACEMENT2D(#10,$);','#11=IFCAXIS2PLACEMENT2D(#10,#112);\n#112=IFCDIRECTION((0.,1.));\n#113=IFCDIRECTION((0.,1.,-1.));').replace('#13=IFCEXTRUDEDAREASOLID(#12,#4,#2,3.);','#13=IFCEXTRUDEDAREASOLID(#12,#4,#113,3.);'),b=await previewIfc4x3Type(await parseIfc4x3Step(source),111n);expect(b.artifact).toHaveLength(1);expect(volume(b.artifact![0])).toBeCloseTo(area*3/Math.sqrt(2),7);});
test("zero optional values match omission and unsupported options diagnose both paths",async()=>{
  const base=await previewIfc4x3Type(await parseIfc4x3Step(text),111n);
  expect(base.artifact).toHaveLength(1);
  const zero=await previewIfc4x3Type(await parseIfc4x3Step(text.replace(dimensions,"4.,2.,0.5,0.5,0.,0.,0.,0.,0.")),111n);
  expect(zero.artifact).toEqual(base.artifact);
  for(const args of ["4.,2.,2.,0.5,$,$,$,$,$","4.,2.,0.5,4.,$,$,$,$,$","4.,2.,0.5,0.5,$,0.1,$,$,$","4.,2.,0.5,0.5,$,$,0.1,$,$","4.,2.,0.5,0.5,$,$,$,0.1,$","4.,2.,0.5,0.5,$,$,$,$,0.1","4.,2.,1.E-20,0.5,$,$,$,$,$"]){
    const snapshot=await parseIfc4x3Step(text.replace(dimensions,args));
    const a=await extractIfc4x3Triangles(snapshot),b=await previewIfc4x3Type(snapshot,111n);
    expect(a.artifact?.some(mesh=>mesh.productId===16n)??false).toBe(false);
    expect(b.artifact?.length??0).toBe(0);
    expect(a.diagnostics.some(x=>x.severity==="error")&&b.diagnostics.some(x=>x.severity==="error")).toBe(true);
  }
});

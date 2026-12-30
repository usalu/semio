import {test,expect} from "bun:test";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{parseIfc4x3Step,ifcNumber}=await import(resolve(root,"🚪️io/step.ts")),{extractIfc4x3Triangles}=await import(resolve(root,"🚪️io/geometry.ts"));
test("original advanced shell is curved with clamped near-bilinear patches and closed edge loops",async()=>{
 const snapshot=await parseIfc4x3Step(await Bun.file(resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc")).text()),g=new Map(snapshot.entities.map((x:any)=>[x.id,x])),get=(id:bigint)=>{const a:any=g.get(id);expect(a).toBeDefined();return a},point=(id:bigint)=>get(id).args[0].value.map((x:any)=>ifcNumber(x));
 const shell=get(29n),faces=shell.args[0].value.map((v:any)=>get(v.value)),edges=new Map<bigint,number[]>();
 expect(faces.map((x:any)=>x.id)).toEqual([104n,115n,131n,147n,163n,179n]);
 let twoDimensional=0,maxResidual=0;
 for(const face of faces){
  const bound=get(face.args[0].value[0].value),loop=get(bound.args[0].value);expect(bound.name).toBe("IFCFACEOUTERBOUND");expect(loop.name).toBe("IFCEDGELOOP");
  const vertices:bigint[]=[];let first:bigint|undefined,last:bigint|undefined;
  for(const entry of loop.args[0].value){
   const oriented=get(entry.value),edge=get(oriented.args[2].value),forward=oriented.args[3].value==="T",start=edge.args[forward?0:1].value,end=edge.args[forward?1:0].value;
   expect(oriented.name).toBe("IFCORIENTEDEDGE");expect(edge.name).toBe("IFCEDGECURVE");if(first===undefined)first=start;if(last!==undefined)expect(start).toBe(last);last=end;vertices.push(start);
   const p=get(edge.args[2].value);expect(p.name).toBe("IFCPOLYLINE");const ps=p.args[0].value.map((v:any)=>point(v.value));expect(ps).toHaveLength(2);if(ps[0].length===2)twoDimensional++;
   const va=point(get(edge.args[0].value).args[0].value),vb=point(get(edge.args[1].value).args[0].value);
   for(let j=0;j<ps[0].length;j++){expect(Math.abs(ps[0][j]-va[j])).toBeLessThan(1e-12);expect(Math.abs(ps[1][j]-vb[j])).toBeLessThan(1e-12)}
   const direction=(forward?1:-1)*(bound.args[1].value==="T"?1:-1),list=edges.get(edge.id)??[];list.push(direction);edges.set(edge.id,list);
  }
  expect(last).toBe(first);expect(vertices).toHaveLength(4);
  const surface=get(face.args[1].value);
  if(surface.name==="IFCPLANE")continue;
  expect(surface.name).toBe("IFCBSPLINESURFACEWITHKNOTS");expect(surface.args[0].value).toBe(3n);expect(surface.args[1].value).toBe(1n);
  expect(surface.args[7].value.map((v:any)=>v.value)).toEqual([4n,4n]);expect(surface.args[8].value.map((v:any)=>v.value)).toEqual([2n,2n]);
  const grid=surface.args[2].value.map((row:any)=>row.value.map((v:any)=>point(v.value)));
  expect(grid).toHaveLength(4);for(const row of grid)expect(row).toHaveLength(2);
  for(let i=1;i<=2;i++)for(let j=0;j<2;j++)for(let k=0;k<3;k++){const ideal=grid[0][j][k]+(grid[3][j][k]-grid[0][j][k])*i/3;maxResidual=Math.max(maxResidual,Math.abs(grid[i][j][k]-ideal))}
  const corners=[grid[0][0],grid[0][1],grid[3][0],grid[3][1]],actual=vertices.map(v=>point(get(v).args[0].value));
  for(const p of corners)expect(actual.some(q=>Math.hypot(...p.map((x:number,i:number)=>x-q[i]))<1e-12)).toBe(true);
 }
 expect(twoDimensional).toBe(8);expect(edges.size).toBe(12);expect([...edges.values()].every(v=>v.length===2&&v[0]===-v[1])).toBe(true);expect(maxResidual).toBeLessThan(1e-12);
 const a=point(37n),b=point(39n),c=point(45n),d=point(31n),sub=(x:number[],y:number[])=>x.map((v,i)=>v-y[i]!),u=sub(b,a),v=sub(c,a),w=sub(d,a),det=(u[1]*v[2]-u[2]*v[1])*w[0]+(u[2]*v[0]-u[0]*v[2])*w[1]+(u[0]*v[1]-u[1]*v[0])*w[2];
 expect(Math.abs(det)).toBeGreaterThan(.8);const out=await extractIfc4x3Triangles(snapshot);expect(out.artifact).toHaveLength(0);expect(out.diagnostics.some((d:any)=>d.code==="geometry.unsupported-item"&&d.entityIds.includes(180n))).toBe(true);
});

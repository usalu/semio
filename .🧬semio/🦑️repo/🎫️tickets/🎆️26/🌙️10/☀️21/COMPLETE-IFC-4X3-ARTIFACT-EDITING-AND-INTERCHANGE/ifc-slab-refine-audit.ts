import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {createHash} from 'node:crypto';

const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const {parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts'));
const {extractIfc4x3Triangles}=await import(resolve(root,'🚪️io/geometry.ts'));
const bytes=await readFile(resolve(root,'🧪️fixtures/official/slab-openings.ifc')),snapshot=await parseIfc4x3Step(bytes.toString());
console.log(JSON.stringify({sha256:createHash('sha256').update(bytes).digest('hex'),entities:snapshot.entities.length}));
for(const limit of [undefined,8_000_000]){
 const start=performance.now(),out=await extractIfc4x3Triangles(snapshot,limit===undefined?{}:{booleanEvaluation:{maxWork:limit}}),meshes=out.artifact?.filter(x=>x.productId===303n)??[];
 const volumes=meshes.map(mesh=>{let v=0;for(let i=0;i<mesh.indices.length;i+=3){const a=mesh.positions[mesh.indices[i]!]!,b=mesh.positions[mesh.indices[i+1]!]!,c=mesh.positions[mesh.indices[i+2]!]!;v+=(a[0]!*(b[1]!*c[2]!-b[2]!*c[1]!)+a[1]!*(b[2]!*c[0]!-b[0]!*c[2]!)+a[2]!*(b[0]!*c[1]!-b[1]!*c[0]!))/6;}return v;});
 console.log(JSON.stringify({limit:limit??2_000_000,elapsedMs:performance.now()-start,meshes:meshes.map((x,i)=>({item:String(x.entityId),vertices:x.positions.length,triangles:x.indices.length/3,volume:volumes[i]})),diagnostics:out.diagnostics.filter(d=>d.entityIds.includes(303n)).map(d=>({code:d.code,message:d.message,ids:d.entityIds.map(String)}))}));
}

const {captureIfcGeometryControl}=await import(resolve(root,'🚪️io/geometry/control.ts'));
const {IfcBooleanWork}=await import(resolve(root,'🚪️io/geometry/boolean.ts'));
const {IfcGeometryGraph,ifcMultiply}=await import(resolve(root,'🚪️io/geometry.ts'));
const control=captureIfcGeometryControl({batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
const graph=(await IfcGeometryGraph.capture(snapshot,control)).artifact!;
const context=graph.lookup(5n)!,parent=context.name==='IFCGEOMETRICREPRESENTATIONSUBCONTEXT'?graph.ref(context.args[6]):context;
const operands=await Promise.all([[303n,313n],[325n,322n],[336n,333n]].map(async([product,item])=>({item:graph.lookup(item!)!,world:ifcMultiply(graph.axis(parent.args[4]),await graph.placementAsync(graph.lookup(product!)!.args[5],control))})));
const work=new IfcBooleanWork(control,control.booleanEvaluation,control.curveSampling);
try{const result=await work.subtractPlaced(graph,operands,await graph.lengthScaleAsync(control),control.maxValues!,new Set());console.log(JSON.stringify({work:work.work,peakValues:work.peakValues,usedValues:work.usedValues,result:result.kind}));}finally{work.close();}

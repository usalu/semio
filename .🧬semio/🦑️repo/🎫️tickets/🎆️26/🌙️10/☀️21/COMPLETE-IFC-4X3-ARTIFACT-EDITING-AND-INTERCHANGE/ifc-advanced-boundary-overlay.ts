/** 🧷 Guarded ticket-only source overlay for advanced-boundary observations. */
import {readFileSync,existsSync} from 'node:fs';
import {resolve} from 'node:path';
import {createHash} from 'node:crypto';
import {root} from './ifc-straight-sectioned-solid-fixture.ts';
const hash=(s:string)=>createHash('sha256').update(s).digest('hex');
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw new Error('Expected exactly one source anchor: '+a.slice(0,100));return s.replace(a,b);}
export function advancedBoundaryApp(a:string){
 a=replace(a,'findingSweptPreview: "The bent sweep is shown as a sampled surface.",','findingSweptPreview: "The bent sweep is shown as a sampled surface.", findingAdvancedSelf: "A B-spline boundary is declared self-intersecting; its shape has not been validated.", findingAdvanced2d: "A B-spline boundary uses 2D control points with 3D edge vertices; a validated mapping is required.",');
 a=replace(a,'findingSweptPreview: "Die Vorschau zeigt die gekrümmte Sweep-Fläche als Näherung.",','findingSweptPreview: "Die Vorschau zeigt die gekrümmte Sweep-Fläche als Näherung.", findingAdvancedSelf: "Eine B-Spline-Begrenzung ist als selbstschneidend angegeben; ihre Form wurde nicht geprüft.", findingAdvanced2d: "Eine B-Spline-Begrenzung verwendet 2D-Kontrollpunkte mit 3D-Kantenpunkten; eine geprüfte Zuordnung ist erforderlich.",');
 a=replace(a,'finding.code === "geometry.linear-placement-fallback" ? locale : "en"','finding.code === "geometry.linear-placement-fallback" || finding.code === "geometry.advanced-declared-self-intersection" || finding.code === "geometry.advanced-2d-control-boundary" ? locale : "en"');
 a=replace(a,'finding.code === "geometry.swept-preview" ? text.findingSweptPreview : finding.message','finding.code === "geometry.swept-preview" ? text.findingSweptPreview : finding.code === "geometry.advanced-declared-self-intersection" ? text.findingAdvancedSelf : finding.code === "geometry.advanced-2d-control-boundary" ? text.findingAdvanced2d : finding.message');
 return a;
}
export function advancedBoundaryGeometryUpdates(){
 const geometry=resolve(root,'🚪️io/geometry.ts'),helper=resolve(root,'🚪️io/geometry/advanced-boundary.ts');
 let g=readFileSync(geometry,'utf8');
 const payload=readFileSync(resolve(import.meta.dir,'ifc-advanced-boundary-diagnostics.ts'),'utf8');
 if(hash(g)!=='82983eff4b846f3426f95b00ec1fa66dd0123486a94034dad366f77bf1617340'||existsSync(helper)||hash(payload)!=='3f43e0ea084530167d3ce5867f17c751d96a8ac068d16a95c6ca7a6547ef2712')throw new Error('Advanced boundary geometry guard failed');
 g=replace(g,'import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";','import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";\nimport {inspectAdvancedBoundarySteps} from "./geometry/advanced-boundary.ts";');
 g=replace(g,'  let remainingValues=control.maxValues!;','  let remainingValues=control.maxValues!;\n  let remainingAdvancedNodes=Math.min(4096,control.maxValues!);');
 const prior='if(item.name!=="IFCTRIANGULATEDFACESET") {diagnostics.push({code:"geometry.unsupported-item",severity:"warning",message:`${item.name} requires an explicit evaluator`,entityIds:[product.id,item.id]});continue;}';
 const next=`if(item.name!=="IFCTRIANGULATEDFACESET") {
            if(item.name==="IFCADVANCEDBREP"&&remainingAdvancedNodes>0){
              const result=await runIfcIoSteps(inspectAdvancedBoundarySteps(id=>graph.lookup(id),item.id,{maxNodes:remainingAdvancedNodes,signal:control.signal}),control,'advanced-boundary-inspection');
              remainingAdvancedNodes-=result.visited;
              if(result.complete){
                const declared=result.findings.filter(f=>f.kind==='declared-self-intersection'),dimensional=result.findings.filter(f=>f.kind==='two-dimensional-controls');
                if(declared.length)diagnostics.push({code:'geometry.advanced-declared-self-intersection',severity:'warning',message:'A B-spline boundary is declared self-intersecting; its shape has not been validated.',entityIds:[product.id,item.id,...declared.flatMap(f=>[f.edgeId,f.curveId])]});
                if(dimensional.length)diagnostics.push({code:'geometry.advanced-2d-control-boundary',severity:'warning',message:'A B-spline boundary uses 2D control points with 3D edge vertices; a validated mapping is required.',entityIds:[product.id,item.id,...dimensional.flatMap(f=>[f.edgeId,f.curveId])]});
              }
            }
            diagnostics.push({code:"geometry.unsupported-item",severity:"warning",message:\`${'${item.name}'} requires an explicit evaluator\`,entityIds:[product.id,item.id]});continue;
          }`;
 g=replace(g,prior,next);
 if(hash(g)!=='e48b611caac16c7d75939b35837afcefbb228dbf10836943b81fe5236e10a622')throw new Error('Advanced boundary geometry postimage changed');
 return new Map([[geometry,g],[helper,payload]]);
}
export function advancedBoundaryUpdates(){
 const updates=advancedBoundaryGeometryUpdates(),app=resolve(root,'🧪️prototype/app.ts'),a=readFileSync(app,'utf8');
 if(hash(a)!=='6a74869abddfb8fa0a7058eb90403a88fc77788d9b57161a3a0c6d1d1eb9d8b6')throw new Error('Advanced boundary app guard failed');
 updates.set(app,advancedBoundaryApp(a));return updates;
}

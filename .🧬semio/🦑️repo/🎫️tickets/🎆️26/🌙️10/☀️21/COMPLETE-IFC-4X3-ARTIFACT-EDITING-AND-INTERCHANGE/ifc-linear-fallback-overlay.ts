import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
export const geometry=resolve(root,'🚪️io/geometry.ts'),app=resolve(root,'🧪️prototype/app.ts');
export const pins=new Map([[geometry,'2e9ce30166f6322e228458fab65846eb8fc9f0636208d2ea6319ad608074fd7d'],[app,'c56fb91d4cb7291ee60e5aa62809a25ec9c20271368299aa269ec064cd759782']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('linear fallback anchor: '+a);return s.replace(a,b);}
export function geometrySource(s:string){
 return replace(s,'      const world=await graph.placementAsync(product.args[5],control);',`      let world:IfcMatrix;
      const placement=product.args[5]?.kind==="reference"?graph.ref(product.args[5]):undefined;
      if(placement?.name==="IFCLINEARPLACEMENT"){
        if(placement.args.length!==3||placement.complex?.length||placement.args[0]?.kind!=="reference")throw new IfcStepError("exchange.placement","An explicit parent and simple linear placement are required");
        const relative=graph.ref(placement.args[1]),fallback=graph.ref(placement.args[2]);
        if(relative.name!=="IFCAXIS2PLACEMENTLINEAR"||relative.args.length!==3||relative.complex?.length||fallback.name!=="IFCAXIS2PLACEMENT3D")throw new IfcStepError("exchange.placement","Declared linear and Cartesian placement axes are required");
        const location=graph.ref(relative.args[0]);
        if(location.name!=="IFCPOINTBYDISTANCEEXPRESSION"||location.args.length!==5||location.complex?.length)throw new IfcStepError("exchange.placement","A declared point by distance is required");
        if(fallback.args[1]?.kind==="reference"&&fallback.args[2]?.kind==="reference"){
          const z=ifcNormalizeDirection(graph.vector(fallback.args[1])),x=ifcNormalizeDirection(graph.vector(fallback.args[2]));
          if(Math.hypot(...cross(z,x))<=1e-12)throw new IfcStepError("exchange.placement","Stable nonparallel Cartesian fallback axes are required");
        }
        const parent=await graph.placementAsync(placement.args[0],control);
        await ifcCheckpoint(control,"placements",0,1);
        world=ifcMultiply(parent,graph.axis(placement.args[2]));
        if(!world.every(Number.isFinite)||!ifcMatrixOrientation(world))throw new IfcStepError("exchange.placement","A finite nonsingular authored Cartesian fallback is required");
        diagnostics.push({code:"geometry.linear-placement-fallback",severity:"warning",message:"Preview uses the authored Cartesian fallback for linear placement; it is not independently verified.",entityIds:[product.id,placement.id,fallback.id]});
      }else world=await graph.placementAsync(product.args[5],control);`);
}
export function appSource(s:string){
 s=replace(s,'findingProfileRecovery: "Preview uses the only closed traversal for conflicting trim and segment directions.",','findingProfileRecovery: "Preview uses the only closed traversal for conflicting trim and segment directions.", findingLinearFallback: "Preview uses the authored Cartesian fallback for linear placement; it is not independently verified.",');
 s=replace(s,'findingProfileRecovery: "Die Vorschau verwendet den einzigen geschlossenen Verlauf bei widersprüchlicher Trimm- und Segmentrichtung.",','findingProfileRecovery: "Die Vorschau verwendet den einzigen geschlossenen Verlauf bei widersprüchlicher Trimm- und Segmentrichtung.", findingLinearFallback: "Die Vorschau verwendet die angegebene kartesische Ersatzplatzierung; sie wurde nicht unabhängig geprüft.",');
 s=replace(s,'description.lang = finding.code === "geometry.profile-orientation-recovered" ? locale : "en";','description.lang = finding.code === "geometry.profile-orientation-recovered" || finding.code === "geometry.linear-placement-fallback" ? locale : "en";');
 return replace(s,'description.textContent = finding.code === "geometry.profile-orientation-recovered" ? text.findingProfileRecovery : finding.message;','description.textContent = finding.code === "geometry.profile-orientation-recovered" ? text.findingProfileRecovery : finding.code === "geometry.linear-placement-fallback" ? text.findingLinearFallback : finding.message;');
}
export function register(){const transforms=new Map([[geometry,geometrySource],[app,appSource]]);const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('linear fallback preimage changed '+path);return[path,transforms.get(path)!(s)] as const;}));plugin({name:'linear-fallback',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
export const geometry=resolve(root,'🚪️io/geometry.ts'),polyline=resolve(root,'🚪️io/geometry/polyline.ts'),app=resolve(root,'🧪️prototype/app.ts');
export const pins=new Map([[geometry,'87826e36dbcb9c40f3336ac08152a998e4c75955684a5c80c782f733b04c4168'],[polyline,'fdff33e005e1b5e613d293e6b7de5a5c1349048c454b8839640a18d07c764a16'],[app,'c073cce891453035c983c6946821dd9e8edddccda3279b27ed9605d7792355e5']]);
const replace=(s:string,a:string,b:string,count=1)=>{if(s.split(a).length!==count+1)throw Error('ellipse recovery anchor '+a);return s.replaceAll(a,b);};
const context='{angleScale:number;precision:number}',expanded='{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}';
export function geometrySource(s:string){
 s=replace(s,context,expanded,2);
 s=replace(s,'composite={angleScale,precision};','composite={angleScale,precision,allowRecovery:true};');
 return replace(s,'await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,\'represented\');continue;}\n          if(item.name!=="IFCTRIANGULATEDFACESET")',`await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');
            if(composite?.recovery)diagnostics.push({code:'geometry.profile-orientation-recovered',severity:'warning',message:'Preview uses the unique closed traversal for conflicting authored trim and segment directions.',entityIds:[product.id,composite.recovery.trim,composite.recovery.segment]});
            continue;}
          if(item.name!=="IFCTRIANGULATEDFACESET")`);
}
export function polylineSource(s:string){
 s=replace(s,context,expanded,5);
 s=replace(s,'const trim:{basis:IfcEntity;a:number;b:number;same:"T"|"F"}[]=[];','const trim:{basis:IfcEntity;a:number;b:number;same:"T"|"F";sense:"T"|"F";trimId:bigint;segmentId:bigint}[]=[];');
 s=replace(s,"if(sense.kind!=='enum'||sense.value!=='T'||preference.kind!=='enum'||preference.value!=='PARAMETER')return fail();","if(sense.kind!=='enum'||!['T','F'].includes(sense.value)||preference.kind!=='enum'||preference.value!=='PARAMETER')return fail();");
 s=replace(s,"trim.push({basis:graph.ref(yield* field(curve,'IFCTRIMMEDCURVE','BasisCurve')),a,b,same:same.value as 'T'|'F'});","trim.push({basis:graph.ref(yield* field(curve,'IFCTRIMMEDCURVE','BasisCurve')),a,b,same:same.value as 'T'|'F',sense:sense.value as 'T'|'F',trimId:curve.id,segmentId:segment.id});");
 s=replace(s," if(trim.length===3&&trim[0]!.basis.name==='IFCELLIPSE')return yield* compositeEllipseSectorSteps(graph,trim,frame,scale,policy,maxValues,context);\n if(trim.some(part=>part.same!=='T'))return fail();",` if(trim.length===3&&trim[0]!.basis.name==='IFCELLIPSE'){
  const recovered=context.allowRecovery===true&&trim[0]!.sense==='T'&&trim[0]!.same==='T'&&trim[1]!.sense==='F'&&trim[1]!.same==='T'&&trim[2]!.sense==='T'&&trim[2]!.same==='T';
  if(!recovered&&trim.some(part=>part.sense!=='T'))return fail();
  const result=yield* compositeEllipseSectorSteps(graph,trim,frame,scale,policy,maxValues,context,recovered);
  if(recovered)context.recovery={trim:trim[1]!.trimId,segment:trim[1]!.segmentId};
  return result;
 }
 if(trim.some(part=>part.same!=='T'||part.sense!=='T'))return fail();`);
 s=replace(s,"function* compositeEllipseSectorSteps(graph:IfcGeometryGraph,trim:{basis:IfcEntity;a:number;b:number;same:'T'|'F'}[],frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:"+expanded+"):IfcIoSteps<RingPoint[]>{","function* compositeEllipseSectorSteps(graph:IfcGeometryGraph,trim:{basis:IfcEntity;a:number;b:number;same:'T'|'F'}[],frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:"+expanded+",recovered=false):IfcIoSteps<RingPoint[]>{");
 s=replace(s,"if(trim.length!==3||trim[0]!.same!=='T'||trim[1]!.same!=='F'||trim[2]!.same!=='T')return fail();","if(trim.length!==3||trim[0]!.same!=='T'||trim[1]!.same!==(recovered?'T':'F')||trim[2]!.same!=='T')return fail();");
 s=replace(s," if(!near(b,endpoints[0]!)||!near(a,endpoints[1]!))return fail();",` if(recovered){
  const routes:{first:boolean;last:boolean}[]=[];
  for(const firstReverse of [false,true])for(const lastReverse of [false,true]){
   const firstStart=firstReverse?endpoints[0]!:center,firstEnd=firstReverse?center:endpoints[0]!;
   const lastStart=lastReverse?endpoints[1]!:center,lastEnd=lastReverse?center:endpoints[1]!;
   if(near(b,firstStart)&&near(firstEnd,lastStart)&&near(lastEnd,a))routes.push({first:firstReverse,last:lastReverse});
  }
  if(routes.length!==1||!routes[0]!.first||routes[0]!.last)return fail();
 }else if(!near(b,endpoints[0]!)||!near(a,endpoints[1]!))return fail();`);
 return s;
}
export function appSource(s:string){
 s=replace(s,'findingWarning: "Warning", findingError: "Error",','findingWarning: "Warning", findingError: "Error", findingProfileRecovery: "Preview uses the only closed traversal for conflicting trim and segment directions.",');
 s=replace(s,'findingWarning: "Warnung", findingError: "Fehler",','findingWarning: "Warnung", findingError: "Fehler", findingProfileRecovery: "Die Vorschau verwendet den einzigen geschlossenen Verlauf bei widersprüchlicher Trimm- und Segmentrichtung.",');
 return replace(s,'description.lang = "en";\n    description.textContent = finding.message;','description.lang = finding.code === "geometry.profile-orientation-recovered" ? locale : "en";\n    description.textContent = finding.code === "geometry.profile-orientation-recovered" ? text.findingProfileRecovery : finding.message;');
}
export function register(){const transforms=new Map([[geometry,geometrySource],[polyline,polylineSource],[app,appSource]]);const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('ellipse recovery preimage changed '+path);return[path,transforms.get(path)!(s)] as const;}));plugin({name:'ellipse-recovery',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

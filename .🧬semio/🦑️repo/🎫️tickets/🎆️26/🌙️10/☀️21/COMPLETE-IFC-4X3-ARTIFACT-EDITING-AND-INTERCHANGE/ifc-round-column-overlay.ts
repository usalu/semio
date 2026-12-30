import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
export const extrusion=resolve(root,'🧪️prototype/extrusion.ts'),app=resolve(root,'🧪️prototype/app.ts');
export const pins=new Map([[extrusion,'a24079dca2eebe8b10fb0f616b1b958300fabafb26737ffe77f3eb4d05fd40cf'],[app,'39911b6cf1a3542b90476305caf3f1cc60ea40e989880e8d9b06c13360035200']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('round column anchor: '+a);return s.replace(a,b);}
export function extrusionSource(s:string){
 s=replace(s,'section?: BeamSection; materialAssignment?:','section?: BeamSection; roundColumn?: { profile: bigint; radius: number }; materialAssignment?:');
 s=replace(s,'  const width = rectangle && dimension(rectangle, "XDIM"), height = rectangle && dimension(rectangle, "YDIM");',`  const width = rectangle && dimension(rectangle, "XDIM"), height = rectangle && dimension(rectangle, "YDIM");
  const circle = columnSafe && profile?.name === "IFCCIRCLEPROFILEDEF" && profile.args.length === 4 && !profile.complex?.length && profileType?.kind === "enum" && profileType.value === "AREA" && dimension(profile, "RADIUS") ? profile : undefined;
  const sectionProfile = rectangle ?? circle;`);
 s=replace(s,'value.value === rectangle?.id','value.value === sectionProfile?.id');
 s=replace(s,'  if (rectangle) {\n    for (const args of [snapshot.header.fileDescription','  if (sectionProfile) {\n    for (const args of [snapshot.header.fileDescription');
 s=replace(s,'value.value === rectangle.id ||','value.value === sectionProfile.id ||');
 s=replace(s,'  if (product.name === "IFCCOLUMN" && !section) return undefined;',`  const roundColumn = circle && columnSafe && ownedProfile === 1 && !sharedProfile
    ? { profile: circle.id, radius: dimension(circle, "RADIUS")!.value }
    : undefined;
  if (product.name === "IFCCOLUMN" && !section && !roundColumn) return undefined;`);
 s=replace(s,'...(section && { section }), ...(materialAssignment && { materialAssignment })','...(section && { section }), ...(roundColumn && { roundColumn }), ...(materialAssignment && { materialAssignment })');
 s+=`
/** ⭕ Validate a bounded, finite nondegenerate round-column preview before publishing its height edit. */
export function validRoundColumnPreview(mesh: { positions: readonly (readonly number[])[]; indices: readonly number[] } | null | undefined): boolean {
  if (!mesh || mesh.indices.length < 36 || mesh.indices.length % 3 || mesh.indices.length > 20000) return false;
  const points = new Set<string>();
  for (let i = 0; i < mesh.indices.length; i += 3) {
    const triangle: number[][] = [];
    for (let j = 0; j < 3; j++) {
      const index = mesh.indices[i + j];
      if (!Number.isSafeInteger(index) || index! < 0 || index! >= mesh.positions.length) return false;
      const point = mesh.positions[index!];
      if (!point || point.length !== 3 || !point.every(Number.isFinite)) return false;
      points.add(point.join(","));
      triangle.push([...point]);
    }
    const [a,b,c] = triangle;
    const u=b!.map((n,k)=>n-a![k]!),v=c!.map((n,k)=>n-a![k]!);
    const scale=Math.max(...u.map(Math.abs),...v.map(Math.abs));
    if (!Number.isFinite(scale) || scale === 0) return false;
    const x=u.map(n=>n/scale),y=v.map(n=>n/scale);
    const cross=[x[1]!*y[2]!-x[2]!*y[1]!,x[2]!*y[0]!-x[0]!*y[2]!,x[0]!*y[1]!-x[1]!*y[0]!];
    if (!cross.every(Number.isFinite) || cross.every(n=>n===0)) return false;
  }
  return points.size >= 12;
}
`;
 return s;
}
export function appSource(s:string){
 s=replace(s,'beamDimensionsDiff, inspectExtrusionDepth, validRectangularExtrusionPreview,','beamDimensionsDiff, inspectExtrusionDepth, validRectangularExtrusionPreview, validRoundColumnPreview,');
 s=replace(s,'kind: "beam" | "column" | "slab" | "wall"','kind: "beam" | "column" | "slab" | "wall" | "round-column"');
 s=replace(s,'!validRectangularExtrusionPreview(mesh)) throw Error','!(kind === "round-column" ? validRoundColumnPreview(mesh) : validRectangularExtrusionPreview(mesh))) throw Error');
 s=replace(s,'    const staged = stageEdit(current, control, { columnSection });',`    const staged = stageEdit(current, control, { columnSection: target.roundColumn ? {product:target.product,item:target.item,kind:"round-column"} : columnSection });`);
 s=replace(s,`    } else {
      edit = await history.executeAsync({ mutation: "setEntityValue", id: target.item, index: target.index, path: [], value }, revision, options, staged.inspect);
    }`,`    } else if (target.roundColumn) {
      const checkCurrent=()=>{
        control.signal.throwIfAborted();
        if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||entity.value!==String(target.product)||history.revision!==revision)throw Error("column.section-unrepresentable");
      };
      const snapshot=await history.readSnapshot(options);
      const fresh=await inspectExtrusionDepth(snapshot,target.product,target.item,control);
      checkCurrent();
      if(fresh?.item!==target.item||fresh.roundColumn?.profile!==target.roundColumn.profile||fresh.roundColumn.radius!==target.roundColumn.radius||fresh.value!==target.value)throw Error("column.section-unrepresentable");
      edit=await history.executeAsync({mutation:"setEntityValue",id:fresh.item,index:fresh.index,path:[],value},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);checkCurrent();});
    } else {
      edit = await history.executeAsync({ mutation: "setEntityValue", id: target.item, index: target.index, path: [], value }, revision, options, staged.inspect);
    }`);
 return s;
}
export function register(){const transforms=new Map([[extrusion,extrusionSource],[app,appSource]]);const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('round column preimage changed '+path);return[path,transforms.get(path)!(s)] as const;}));plugin({name:'round-column',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

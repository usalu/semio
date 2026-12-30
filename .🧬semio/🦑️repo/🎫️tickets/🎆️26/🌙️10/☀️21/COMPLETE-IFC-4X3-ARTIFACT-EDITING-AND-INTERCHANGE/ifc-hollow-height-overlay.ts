import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const extrusion=resolve(root,'extrusion.ts'),app=resolve(root,'app.ts');
export const pins=new Map([[extrusion,'a45e69c41bb5a5e4985bd692572f4f6bd7ef2a2f13057d9c1b1f75d982a9662e'],[app,'53b5f174139d582ddc533ceb2e576404fbaf9a1bd0a79987bfd5792ed38308fa']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('hollow height anchor: '+a);return s.replace(a,b);}
export function extrusionSource(s:string){
 s=replace(s,'roundColumn?: { profile: bigint; radius: Dimension };','roundColumn?: { profile: bigint; radius: Dimension }; hollowColumn?: { profile: bigint; radius: number; thickness: number };');
 s=replace(s,'  const sectionProfile = rectangle ?? circle;',`  const outer = profile?.name === "IFCCIRCLEHOLLOWPROFILEDEF" ? dimension(profile,"RADIUS") : undefined;
  const thickness = profile?.name === "IFCCIRCLEHOLLOWPROFILEDEF" ? dimension(profile,"WALLTHICKNESS") : undefined;
  const hollow = columnSafe && profile?.name === "IFCCIRCLEHOLLOWPROFILEDEF" && profile.args.length === 5 && !profile.complex?.length && profileType?.kind === "enum" && profileType.value === "AREA" && outer && thickness && thickness.value < outer.value ? profile : undefined;
  const sectionProfile = rectangle ?? circle ?? hollow;`);
 s=replace(s,'  if (product.name === "IFCCOLUMN" && !section && !roundColumn) return undefined;',`  const hollowColumn = hollow && columnSafe && ownedProfile === 1 && !sharedProfile
    ? { profile: hollow.id, radius: outer!.value, thickness: thickness!.value }
    : undefined;
  if (product.name === "IFCCOLUMN" && !section && !roundColumn && !hollowColumn) return undefined;`);
 return replace(s,'...(roundColumn && { roundColumn }), ...(materialAssignment && { materialAssignment })','...(roundColumn && { roundColumn }), ...(hollowColumn && { hollowColumn }), ...(materialAssignment && { materialAssignment })');
}
export function appSource(s:string){
 s=replace(s,'!!(extrusion?.section || extrusion?.roundColumn)','!!(extrusion?.section || extrusion?.roundColumn || extrusion?.hollowColumn)');
 s=replace(s,'columnSection: target.roundColumn ? {product:target.product,item:target.item,kind:"round-column"} : columnSection','columnSection: target.roundColumn || target.hollowColumn ? {product:target.product,item:target.item,kind:"round-column"} : columnSection');
 s=replace(s,`    } else if (target.roundColumn) {`,`    } else if (target.hollowColumn) {
      const checkCurrent=()=>{
        control.signal.throwIfAborted();
        if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||entity.value!==String(target.product)||history.revision!==revision)throw Error("column.section-unrepresentable");
      };
      const snapshot=await history.readSnapshot(options);
      const fresh=await inspectExtrusionDepth(snapshot,target.product,target.item,control);
      checkCurrent();
      if(fresh?.item!==target.item||fresh.hollowColumn?.profile!==target.hollowColumn.profile||fresh.hollowColumn.radius!==target.hollowColumn.radius||fresh.hollowColumn.thickness!==target.hollowColumn.thickness||fresh.value!==target.value)throw Error("column.section-unrepresentable");
      normalizeRoundDraft=()=>{
        if(extrusionDepth.value===depthText&&extrusionDepth.valueAsNumber===numeric)extrusionDepth.value=String(numeric);
        reconcileUnloadProtection();
      };
      if(numeric===fresh.value){normalizeRoundDraft();return;}
      edit=await history.executeAsync({mutation:"setEntityValue",id:fresh.item,index:fresh.index,path:[],value},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);checkCurrent();});
    } else if (target.roundColumn) {`);
 return s;
}
export function register(){const transforms=new Map([[extrusion,extrusionSource],[app,appSource]]);const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('hollow height preimage changed '+path);return[path,transforms.get(path)!(s)] as const;}));plugin({name:'hollow-height',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

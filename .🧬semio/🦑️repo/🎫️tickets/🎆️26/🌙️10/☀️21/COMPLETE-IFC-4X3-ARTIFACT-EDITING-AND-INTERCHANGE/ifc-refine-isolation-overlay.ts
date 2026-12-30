import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const app=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts');
export const pins=new Map([[app,'458ad9e9b9bb6d1244bd96a5982bcd8497d1488d24b6a5798f020ce433f998f7']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('refine isolation anchor: '+a);return s.replace(a,b);}
export function appSource(s:string){
 const start='    const visible = placedPreview(current)!;\n',end='    control.signal.throwIfAborted();\n    current.isolation = { id, camera: { ...camera }, view: { ...visible, ...framing, meshes, textures } };';
 const at=s.indexOf(start),stop=s.indexOf(end,at);
 if(at<0||stop<0||s.indexOf(start,at+start.length)!==-1)throw Error('isolation body anchor changed');
 const body=s.slice(at+start.length,stop).replace('current.productMeshes.get(id)','products.get(id)');
 const helper=`async function deriveIsolationPreview(current: Model, visible: Preview, products: Model["productMeshes"], id: string, control: OperationControl): Promise<Preview> {
${body}    control.signal.throwIfAborted();
    return { ...visible, ...framing, meshes, textures };
}

`;
 s=s.slice(0,at)+`    const visible = placedPreview(current)!;
    const isolated = await deriveIsolationPreview(current,visible,current.productMeshes,id,control);
    control.signal.throwIfAborted();
    current.isolation = { id, camera: { ...camera }, view: isolated };`+s.slice(stop+end.length);
 s=replace(s,'function closeIsolation(current: Model): void {',helper+'function closeIsolation(current: Model): void {');
 s=replace(s,'const retainedHistory=source.history,retainedSnapshot=source.snapshot,previous=current.placed,revision=retainedHistory?.revision;','const retainedHistory=source.history,retainedSnapshot=source.snapshot,previous=current.placed,previousIsolation=current.isolation,previousVisibility=current.visibility,previousSpatial=current.spatial,previousSelection=entity.value,revision=retainedHistory?.revision;');
 s=replace(s,'    const previousFailures=new Set(previous.findings.filter(f=>f.code==="geometry.opening-subtraction").flatMap(f=>f.entityIds.map(String)));',`    const isolated = previousIsolation
      ? await deriveIsolationPreview(current,visibility?.view??view,products,previousIsolation.id,control)
      : undefined;
    const previousFailures=new Set(previous.findings.filter(f=>f.code==="geometry.opening-subtraction").flatMap(f=>f.entityIds.map(String)));`);
 s=replace(s,'||current.placed!==previous)throw Error("The opening preview is no longer current");','||current.placed!==previous||current.isolation!==previousIsolation||current.visibility!==previousVisibility||current.spatial!==previousSpatial||entity.value!==previousSelection)throw Error("The opening preview is no longer current");');
 s=replace(s,'    current.openingWork = maxWork;\n    closeIsolation(current);',`    current.openingWork = maxWork;
    if(previousIsolation&&isolated)current.isolation={...previousIsolation,view:{...isolated,center:previousIsolation.view.center,radius:previousIsolation.view.radius}};`);
 return s;
}
export function register(){const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('refine isolation preimage changed '+path);return[path,appSource(s)] as const;}));plugin({name:'refine-isolation',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

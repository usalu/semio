import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const app=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts');
export const pins=new Map([[app,'8adf3dc5637e817f1430fe307b5e0d20aa6b2225d8a1f3e64fbe634a0d27fd01']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('refine budget anchor: '+a);return s.replace(a,b);}
export function appSource(s:string){
 s=replace(s,`  refineOpenings.hidden = source?.edition !== "IFC4X3_ADD2" || !!model?.typePreview || !!model?.openingWork ||
    !model?.placed.findings.some(finding => finding.code === "geometry.opening-subtraction");
  refineOpenings.disabled = locked || opening;`,`  const retryableOpening = model?.placed.findings.some(finding => finding.code === "geometry.opening-subtraction" && (finding.message.includes("boolean-work-limit") || finding.message.includes("shared Boolean work grant is exhausted")));
  const openingLimit = (model?.openingWork ?? 0) >= 32_000_000;
  refineOpenings.hidden = source?.edition !== "IFC4X3_ADD2" || !!model?.typePreview || !retryableOpening;
  refineOpenings.disabled = locked || opening || openingLimit;
  if (locale) refineOpenings.textContent = openingLimit
    ? locale === "de" ? "Grenze der Öffnungsvorschau erreicht" : "Opening preview limit reached"
    : labels[locale].refineOpenings;`);
 s=replace(s,'if (!current || source?.edition !== "IFC4X3_ADD2" || refineOpenings.hidden) return;','if (!current || source?.edition !== "IFC4X3_ADD2" || refineOpenings.hidden || refineOpenings.disabled) return;');
 s=replace(s,`    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    const maxWork = 8_000_000;
    const { view, products } = await preparePlacedPreview(snapshot, current.hasTextureMaps, control, maxWork);
    const visibility = await applyModelVisibility(view, products, current.visibility?.hidden, control);
    control.signal.throwIfAborted();`,`    const retainedHistory=source.history,retainedSnapshot=source.snapshot,previous=current.placed,revision=retainedHistory?.revision;
    const snapshot = retainedHistory ? await retainedHistory.readSnapshot(editControl(control)) : retainedSnapshot;
    if (!snapshot) throw Error("The opening preview source is unavailable");
    const maxWork = Math.min(32_000_000, (current.openingWork ?? 4_000_000) * 2);
    const { view, products } = await preparePlacedPreview(snapshot, current.hasTextureMaps, control, maxWork);
    const visibility = await applyModelVisibility(view, products, current.visibility?.hidden, control);
    const previousFailures=new Set(previous.findings.filter(f=>f.code==="geometry.opening-subtraction").flatMap(f=>f.entityIds.map(String)));
    for(let i=0;i<view.findings.length;i++){
      if(i%1024===0)await ifcCheckpoint(control,"opening-refine-check",i,view.findings.length);
      const finding=view.findings[i]!;
      if(finding.code==="geometry.opening-subtraction" && finding.entityIds.length && !previousFailures.has(String(finding.entityIds[0])))throw Error("A previously completed opening could not be retained");
    }
    for(let i=0;i<snapshot.entities.length;i++){
      if(i%1024===0)await ifcCheckpoint(control,"opening-refine-check",i,snapshot.entities.length);
      const relation=snapshot.entities[i]!,host=relation.args[4];
      if(relation.name!=="IFCRELVOIDSELEMENT"||host?.kind!=="reference"||previousFailures.has(String(relation.id)))continue;
      const id=String(host.value);
      if(current.productMeshes.get(id)&&!products.get(id))throw Error("A previously completed opening preview could not be retained");
    }
    control.signal.throwIfAborted();
    if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==retainedSnapshot||retainedHistory?.revision!==revision||current.placed!==previous)throw Error("The opening preview is no longer current");`);
 return s;
}
export function register(){const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('refine budget preimage changed '+path);return[path,appSource(s)] as const;}));plugin({name:'refine-budget',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const appFile=resolve(root,"app.ts"),panelFile=resolve(root,"earlier-property-panel.ts");
function replace(input:string,a:string,b:string):string{if(input.split(a).length!==2)throw Error("Locale draft anchor: "+a.slice(0,100));return input.replace(a,b);}
export function localeDraftSource(input:string):string{
 input=replace(input,'  const draft = locale && model ? name.value : undefined;\n  const beamDraft = locale && model?.extrusionByProduct.get(entity.value)?.section ? [extrusionDepth.value, beamSectionWidth.value, beamSectionHeight.value] as const : undefined;\n','');
 input=replace(input,'  locale = selected;\n  document.documentElement.lang = selected;','  const previousLocale = locale;\n  locale = selected;\n  document.documentElement.lang = selected;');
 return replace(input,'  readEntity();\n  if (draft !== undefined) name.value = draft;\n  refreshUnloadProtection();\n  if (beamDraft) [extrusionDepth.value, beamSectionWidth.value, beamSectionHeight.value] = beamDraft;\n  if (model) void findEntities();',`  for (const option of field.options) option.textContent = text[option.value as TextField] ?? text.name;
  const key = field.value as TextField, slot = model?.entities.get(entity.value)?.fields.get(key);
  element("namelabel").textContent = text[key] ?? text.name;
  name.placeholder = slot && slot.value === undefined ? text.emptyField : "";
  const idText = globalIdText();
  element("global-id-label").textContent = idText.label;
  globalIdCopy.textContent = idText.copy;
  globalIdValue.placeholder = idText.absent;
  globalIdStatus.textContent = "";
  updateControls();
  refreshUnloadProtection();
  if (model) {
    const query = search.value.trim().normalize("NFC");
    if (!searchPending && previousLocale && query.toLocaleLowerCase(previousLocale) === query.toLocaleLowerCase(selected)) {
      const pinned = entity.querySelector("optgroup");
      if (pinned) pinned.label = text.searchSelected;
      if (!matched.length) searchResult.textContent = text.searchEmpty;
    } else void findEntities();
  }`);
}
export function localePanelSource(input:string):string{
 return replace(input,`   const options=rows.slice(page*pageSize,(page+1)*pageSize).map(item=>{
    const option=doc.createElement("option"),key=rowKey(item);
    option.value=key;
    option.textContent=(item.setName||"#"+item.set)+" · "+item.name+(eligible===key&&allowEditing?"":text?" ("+text.readOnly+")":"");
    return option;
   });
   selector.replaceChildren(...options);`,`   const visible=rows.slice(page*pageSize,(page+1)*pageSize);
   const stable=renderedOptions?.rows===rows&&renderedOptions.page===page&&renderedOptions.eligible===eligible&&selector.options.length===visible.length&&visible.every((item,index)=>selector.options[index]?.value===rowKey(item));
   const options=visible.map((item,index)=>{
    const option=stable?selector.options[index]!:doc.createElement("option"),key=rowKey(item);
    if(!stable)option.value=key;
    option.textContent=(item.setName||"#"+item.set)+" · "+item.name+(eligible===key&&allowEditing?"":text?" ("+text.readOnly+")":"");
    return option;
   });
   if(!stable)selector.replaceChildren(...options);`);
}
export function register(){const pins=new Map([[appFile,'09f0ba3a3ab8b7f740707789cf879b0c1b73f8b894877625f462ffd730eedf47'],[panelFile,'b2f468acd81479fe33705bef88849403ff4b22ce24dae971820ab7ee08a211db']]);const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Locale draft preimage changed: '+path);return source;};const sources=new Map([[appFile,localeDraftSource(read(appFile))],[panelFile,localePanelSource(read(panelFile))]]);plugin({name:'locale-draft',setup(build){for(const [path,content] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents:content,loader:'ts',resolveDir:dirname(path)}));}}});}

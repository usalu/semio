import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const extrusion=resolve(root,'extrusion.ts'),app=resolve(root,'app.ts'),index=resolve(root,'index.html');
export const pins=new Map([[extrusion,'82c8acdf00d87e61c8c22ffe45295ad8808f79da3436e6d428d132158d5f214e'],[app,'f60dda448d794bd627cad9523d6ed7a6703fd5402a92d42db5a535cf4f64c0a4'],[index,'0891d3d9f7d2ba1b06d1682dd4eca45fae32a2ae6b4b4fd145035c121b8d0e7f']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('round radius anchor: '+a);return s.replace(a,b);}
export function indexSource(s:string){return replace(s,'                <button type="submit" id="extrusion-apply"></button>',`                <label id="round-radius-field" hidden><span id="round-radius-label"></span> <input id="round-radius" type="number" step="any" min="0" required disabled></label>
                <button type="submit" id="extrusion-apply"></button>`);}
export function extrusionSource(s:string){
 s=replace(s,'roundColumn?: { profile: bigint; radius: number }','roundColumn?: { profile: bigint; radius: Dimension }');
 s=replace(s,'? { profile: circle.id, radius: dimension(circle, "RADIUS")!.value }','? { profile: circle.id, radius: dimension(circle, "RADIUS")! }');
 const anchor='/** 🧱 Checks the extracted, world-space rectangular column mesh before publication. */';
 return replace(s,anchor,`/** ⭕ Stage one reversible height and radius change for a private circular column. */
export function roundDimensionsDiff(target: ExtrusionDepth, height: IfcValue, radius: IfcValue): IfcDiff {
  const section=target.roundColumn;
  if(!section)throw Error("column.section-unrepresentable");
  const groups:{id:bigint;field:Dimension;value:IfcValue}[]=[
    {id:target.item,field:target,value:height},
    {id:section.profile,field:section.radius,value:radius},
  ];
  const modified=groups.flatMap(({id,field,value})=>{
    if(value.kind!=="real"||!Number.isFinite(ifcNumber(value))||ifcNumber(value)<=0)throw Error("column.section-unrepresentable");
    return ifcNumber(value)===field.value?[]:[{id,diff:{args:{modified:[{index:field.index,value}]}}}];
  });
  return {entities:{modified}};
}

`+anchor);
}
export function appSource(s:string){
 s=replace(s,'beamDimensionsDiff, inspectExtrusionDepth,','beamDimensionsDiff, roundDimensionsDiff, inspectExtrusionDepth,');
 s=replace(s,'const beamSectionHeight = element<HTMLInputElement>("beam-section-height");','const beamSectionHeight = element<HTMLInputElement>("beam-section-height");\nconst roundRadius = element<HTMLInputElement>("round-radius");');
 s=replace(s,'extrusionDepth,beamSectionWidth,beamSectionHeight,...placementInput','extrusionDepth,beamSectionWidth,beamSectionHeight,roundRadius,...placementInput');
 s=replace(s,'if(extrusion.section&&(beamSectionWidth.validity.badInput||beamSectionHeight.validity.badInput||beamSectionWidth.value!==String(extrusion.section.width.value)||beamSectionHeight.value!==String(extrusion.section.height.value)))return true;','if(extrusion.section&&(beamSectionWidth.validity.badInput||beamSectionHeight.validity.badInput||beamSectionWidth.value!==String(extrusion.section.width.value)||beamSectionHeight.value!==String(extrusion.section.height.value)))return true;if(extrusion.roundColumn&&(roundRadius.validity.badInput||roundRadius.value!==String(extrusion.roundColumn.radius.value)))return true;');
 s=replace(s,'  beamSectionWidth.disabled = beamSectionHeight.disabled = extrusionDepth.disabled || beamSectionFields.hidden;',`  beamSectionWidth.disabled = beamSectionHeight.disabled = extrusionDepth.disabled || beamSectionFields.hidden;
  element("round-radius-field").hidden = !extrusion?.roundColumn;
  roundRadius.disabled = extrusionDepth.disabled || !extrusion?.roundColumn;`);
 s=replace(s,'column = selected?.typeName === "IFCCOLUMN" && !!extrusion?.section','column = selected?.typeName === "IFCCOLUMN" && !!(extrusion?.section || extrusion?.roundColumn)');
 s=replace(s,'    extrusionApply.textContent = extrusion?.section ? text.beamDimensionsApply : text.extrusionApply;',`    element("round-radius-label").textContent = locale === "de" ? "Radius (Modelleinheiten)" : "Radius (model units)";
    extrusionApply.textContent = extrusion?.section || extrusion?.roundColumn ? text.beamDimensionsApply : text.extrusionApply;`);
 s=replace(s,'(beam || selected?.typeName === "IFCCOLUMN") && extrusion && !extrusion.section ? text.beamSectionUnavailable','(beam || selected?.typeName === "IFCCOLUMN") && extrusion && !extrusion.section && !extrusion.roundColumn ? text.beamSectionUnavailable');
 s=replace(s,'  reflectBeamSection(extrusion?.section);\n  reflectPlacement(model?.placementByProduct.get(entity.value));','  reflectBeamSection(extrusion?.section);\n  roundRadius.value = extrusion?.roundColumn ? String(extrusion.roundColumn.radius.value) : "";\n  reflectPlacement(model?.placementByProduct.get(entity.value));');
 s=replace(s,'      if (extrusion.section) current.extrusionByItem.set(extrusion.section.profile, extrusion);','      if (extrusion.section) current.extrusionByItem.set(extrusion.section.profile, extrusion);\n      if (extrusion.roundColumn) current.extrusionByItem.set(extrusion.roundColumn.profile, extrusion);');
 s=replace(s,'    reflectBeamSection(extrusion?.section);\n    reflectPlacement(placement);','    reflectBeamSection(extrusion?.section);\n    roundRadius.value = extrusion?.roundColumn ? String(extrusion.roundColumn.radius.value) : "";\n    reflectPlacement(placement);');
 s=replace(s,'index === target.section?.width.index || index === target.section?.height.index)) affected.push(target);','index === target.section?.width.index || index === target.section?.height.index || index === target.roundColumn?.radius.index)) affected.push(target);');
 s=replace(s,'  const sectionSize = [beamSectionWidth.valueAsNumber, beamSectionHeight.valueAsNumber] as const;','  const sectionSize = [beamSectionWidth.valueAsNumber, beamSectionHeight.valueAsNumber] as const;\n  const radiusNumber = roundRadius.valueAsNumber, radiusText = roundRadius.value, depthText = extrusionDepth.value;');
 s=replace(s,'    let edit: IfcEditEvent | undefined;\n    if (target.section) {','    let edit: IfcEditEvent | undefined;\n    let normalizeRoundDraft: (() => void) | undefined;\n    if (target.section) {');
 s=replace(s,'fresh.roundColumn.radius!==target.roundColumn.radius||fresh.value!==target.value','fresh.roundColumn.radius.index!==target.roundColumn.radius.index||fresh.roundColumn.radius.value!==target.roundColumn.radius.value||fresh.value!==target.value');
 s=replace(s,'      edit=await history.executeAsync({mutation:"setEntityValue",id:fresh.item,index:fresh.index,path:[],value},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);checkCurrent();});',`      const radius=ifcReal(radiusNumber);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog,fresh.roundColumn.radius.domain,radius),control,"validate-round-radius");
      checkCurrent();
      const diff=roundDimensionsDiff(fresh,value,radius);
      normalizeRoundDraft=()=>{
        if(roundRadius.value===radiusText&&roundRadius.valueAsNumber===radiusNumber)roundRadius.value=String(radiusNumber);
        if(extrusionDepth.value===depthText&&extrusionDepth.valueAsNumber===numeric)extrusionDepth.value=String(numeric);
        reconcileUnloadProtection();
      };
      if(!diff.entities?.modified?.length){normalizeRoundDraft();return;}
      edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);checkCurrent();});`);
 s=replace(s,'    staged.publish();\n    showEdit(current, history, edit);\n  });\n};\n\nplacementForm.onsubmit', '    staged.publish();\n    showEdit(current, history, edit);\n    normalizeRoundDraft?.();\n  });\n};\n\nplacementForm.onsubmit');
 return replace(s,'      const placement = current.placementByPoint.get(id);',`      if (extrusion?.roundColumn?.profile === id) {
        const value=diff.args?.modified?.find(change=>change.index===extrusion.roundColumn!.radius.index)?.value;
        if(value?.kind==="real")extrusion.roundColumn.radius.value=ifcNumber(value);
        if(String(extrusion.product)===entity.value)roundRadius.value=String(extrusion.roundColumn.radius.value);
      }
      const placement = current.placementByPoint.get(id);`);
}
export function register(){const transforms=new Map([[extrusion,extrusionSource],[app,appSource],[index,indexSource]]);const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('round radius preimage changed '+path);return[path,transforms.get(path)!(s)] as const;}));plugin({name:'round-radius',setup(build){for(const [path,contents] of sources){if(path===index)continue;const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

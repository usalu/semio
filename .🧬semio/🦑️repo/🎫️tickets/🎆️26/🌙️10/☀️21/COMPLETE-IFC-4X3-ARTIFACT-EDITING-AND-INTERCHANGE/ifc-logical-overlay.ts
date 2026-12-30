import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const appFile=resolve(root,'app.ts'),propertiesFile=resolve(root,'properties.ts'),htmlFile=resolve(root,'index.html');
export const pins=new Map([[appFile,'809c4dc953dc5064818af3cb1cb1332df568fd733f9d253b672ce7a8d5c59cb0'],[propertiesFile,'6de2c9611b840607fa23607fbebd6c1f2be08d56cef0bc8d2cec89bfc3651f57'],[htmlFile,'cc9deb5eec412f4f64265985d0aacd2281113e128def2591e3ec492a50ba5414']]);
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Logical anchor: '+a.slice(0,100));return input.replace(a,b);}
export function logicalPropertiesSource(input:string){
 input=replace(input,'["IFCINTEGER", "integer"], ["IFCBOOLEAN", "boolean"],','["IFCINTEGER", "integer"], ["IFCBOOLEAN", "boolean"], ["IFCLOGICAL", "boolean"],');
 input=replace(input,'propertyScalar(kind: PropertyKind, value: IfcValue | undefined):','propertyScalar(kind: PropertyKind, value: IfcValue | undefined, type?: string):');
 input=replace(input,'(value.value === "T" || value.value === "F")','(value.value === "T" || value.value === "F" || type === "IFCLOGICAL" && value.value === "U")');
 input=replace(input,'if (input !== "T" && input !== "F")','if (input !== "T" && input !== "F" && !(property.type === "IFCLOGICAL" && input === "U"))');
 return replace(input,'propertyScalar(scalar.kind, scalar.value)','propertyScalar(scalar.kind, scalar.value, scalar.type)');
}
export function logicalAppSource(input:string){
 input=replace(input,'propertyTrue: "True", propertyFalse: "False",','propertyTrue: "True", propertyFalse: "False", propertyUnknown: "Unknown",');
 input=replace(input,'propertyTrue: "Wahr", propertyFalse: "Falsch",','propertyTrue: "Wahr", propertyFalse: "Falsch", propertyUnknown: "Unbekannt",');
 input=replace(input,'  propertyBoolean.disabled = propertyLocked;','  propertyBoolean.disabled = propertyLocked;\n  const logicalUnknown=element<HTMLOptionElement>("property-unknown");logicalUnknown.hidden=property?.type!=="IFCLOGICAL";logicalUnknown.disabled=property?.type!=="IFCLOGICAL";');
 input=replace(input,'  element("property-false").textContent = text.propertyFalse;','  element("property-false").textContent = text.propertyFalse;\n  element("property-unknown").textContent = text.propertyUnknown;');
 const anchor='propertyScalar(property.kind, scalar)';if(input.split(anchor).length!==3)throw Error('Logical property publication anchors');return input.replaceAll(anchor,'propertyScalar(property.kind, scalar, property.type)');
}
export function logicalHtmlSource(input:string){return replace(input,'<option id="property-false" value="F"></option></select>','<option id="property-false" value="F"></option><option id="property-unknown" value="U" hidden disabled></option></select>');}
export function register(){const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Logical preimage changed: '+path);return source;};const sources=new Map([[propertiesFile,logicalPropertiesSource(read(propertiesFile))],[appFile,logicalAppSource(read(appFile))]]);read(htmlFile);plugin({name:'logical-property',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}

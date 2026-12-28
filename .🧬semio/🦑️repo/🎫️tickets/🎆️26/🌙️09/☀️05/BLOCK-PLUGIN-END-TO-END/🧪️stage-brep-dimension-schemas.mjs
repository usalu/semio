import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const source={type:"object",additionalProperties:false,properties:{schema:{const:"s.stdio.semio@v1/brep"},sourceId:{type:"string",minLength:1,maxLength:256,pattern:"\\S"},unit:{enum:["m","mm"]},frame:{enum:["right-handed-y-up","right-handed-z-up"]},packBase64:{type:"string",minLength:4,maxLength:5464,pattern:"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$"}},required:["schema","sourceId","unit","frame","packBase64"]};
const patches=[];
for(const dim of ["◻️2d","🧊️3d","🖐️5d"]){
 const root=`✏️s/🔌️plugins/🧱️block/🗿️artifacts/${dim}/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema`;
 const entries=[["🔣️.json",j=>{if(j.$defs.BlockBrepSource||j.$defs.BlockRepresentation.properties.source)throw Error("already present");j.$defs.BlockBrepSource=source;j.$defs.BlockRepresentation.properties.source={anyOf:[{$ref:"#/$defs/BlockBrepSource"},{type:"null"}]}}]];
 if(dim!=="◻️2d")entries.push(["🧬️mutations/🧱create-representation/🧬️schema/🔣️.json",j=>{const p=j.properties.representation.properties;if(p.source)throw Error("already present");p.source={anyOf:[source,{type:"null"}]}}]);
 for(const [suffix,modify] of entries){
  const path=`${root}/${suffix}`,before=readFileSync(path,"utf8"),j=JSON.parse(before);modify(j);patches.push(createPatch(path,before,JSON.stringify(j,null,2)+"\n","live","proposed"));
 }
}
const output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-dimension-schemas.patch");mkdirSync(dirname(output),{recursive:true});writeFileSync(output,patches.join(""));console.log(`staged ${patches.length} dimension and mutation schemas in ${output}`);

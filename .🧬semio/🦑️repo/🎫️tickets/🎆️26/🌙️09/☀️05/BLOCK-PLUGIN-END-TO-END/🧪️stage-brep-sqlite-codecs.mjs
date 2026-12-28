import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const changes=[];
function replaceOne(text,old,next,label){if(text.split(old).length!==2)throw Error(`${label}: anchor changed`);return text.replace(old,next)}
function add(file,transform){const before=readFileSync(file,"utf8"),after=transform(before);changes.push(createPatch(file,before,after,"live","proposed"))}
const columns="source_schema TEXT, source_id TEXT, source_unit TEXT, source_frame TEXT, source_pack_base64 TEXT";
const check="CHECK ((source_schema IS NULL AND source_id IS NULL AND source_unit IS NULL AND source_frame IS NULL AND source_pack_base64 IS NULL) OR (source_schema IS NOT NULL AND source_id IS NOT NULL AND source_unit IS NOT NULL AND source_frame IS NOT NULL AND source_pack_base64 IS NOT NULL))";
for(const [dim,n] of [["🧊️3d",3],["🖐️5d",5]]){
 const root=`✏️s/🔌️plugins/🧱️block/🗿️artifacts/${dim}/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot`,table=`block${n}_representation`;
 const line=`CREATE TABLE ${table} (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES block${n}_document(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, name TEXT NOT NULL, mesh_url TEXT, lod TEXT, description TEXT NOT NULL);`;
 const replacement=line.slice(0,-2)+`, ${columns}, ${check});`;
 for(const path of [`${root}/🗄️.sql`,`${root}/🗄️schema/🟦️.ts`])add(path,s=>replaceOne(s,line,replacement,path));
 add(`${root}/🦀️.rs`,s=>{
  s=replaceOne(s,`("${table}", 8)`,`("${table}", 13)`,"native table width");
  const cells='text(&v.mesh_url), text(&v.lod), Cell::Text(&v.description)';
  const source=['schema','source_id','unit','frame','pack_base64'].map(x=>`v.source.as_ref().map(|source| Cell::Text(&source.${x})).unwrap_or(Cell::Null)`).join(', ');
  s=replaceOne(s,cells,`${cells}, ${source}`,"native projection");
  const read='            let description = v.text()?;\n            v.done()?;\n            let (mut tags, mut attrs) = (Vec::new(), Vec::new());';
  const lines='            let description = v.text()?;\n            let source = match (v.optional_text()?, v.optional_text()?, v.optional_text()?, v.optional_text()?, v.optional_text()?) {\n                (None, None, None, None, None) => None,\n                (Some(schema), Some(source_id), Some(unit), Some(frame), Some(pack_base64)) => Some(semio_s_plugin_block::BlockBrepSource { schema, source_id, unit, frame, pack_base64 }),\n                _ => return Err(invalid("Block BRep source columns must be all present or absent")),\n            };\n            v.done()?;\n            let (mut tags, mut attrs) = (Vec::new(), Vec::new());';
  s=replaceOne(s,read,lines,"native source reconstruction");
  return replaceOne(s,'BlockRepresentation { id, name, mesh_url, tags, lod, description, attributes: attrs }','BlockRepresentation { id, name, mesh_url, source, tags, lod, description, attributes: attrs }',"native row construction");
 });
 add(`${root}/🟦️.ts`,s=>{
  const helper='function brepSource(value:unknown){const s=p.strict(value,["schema","sourceId","unit","frame","packBase64"]);return{schema:p.text(s.schema),sourceId:p.text(s.sourceId),unit:p.text(s.unit),frame:p.text(s.frame),packBase64:p.text(s.packBase64)}}\nfunction brepSourceCells(values:(string|null)[]){if(values.every(v=>v===null))return null;if(values.some(v=>v===null))return p.invalid("BRep source columns must be all present or absent");const [schema,sourceId,unit,frame,packBase64]=values as [string,string,string,string,string];return{schema,sourceId,unit,frame,packBase64}}\n';
  s=replaceOne(s,'function capture(value:unknown)',helper+'function capture(value:unknown)',"TS helper");
  s=replaceOne(s,'["id","name","meshUrl","tags","lod","description","attributes"]','["id","name","meshUrl","source","tags","lod","description","attributes"]',"TS row fields");
  s=replaceOne(s,'meshUrl:p.nullable(q.meshUrl,p.text),tags:','meshUrl:p.nullable(q.meshUrl,p.text),source:p.nullable(q.source,brepSource),tags:',"TS row capture");
  s=replaceOne(s,'row.meshUrl,row.lod,row.description]','row.meshUrl,row.lod,row.description,row.source?.schema??null,row.source?.sourceId??null,row.source?.unit??null,row.source?.frame??null,row.source?.packBase64??null]',"TS projection");
  const reader='description:await c.text(),tags:[]';
  return replaceOne(s,reader,'description:await c.text(),source:brepSourceCells([await c.optionalText(),await c.optionalText(),await c.optionalText(),await c.optionalText(),await c.optionalText()]),tags:[]',"TS reconstruction");
 });
}
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-sqlite-codecs-fragment.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,changes.join(""));console.log(`staged incomplete codec fragment ${out}`);

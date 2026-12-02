import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const base=path.dirname(fileURLToPath(import.meta.url)); const dir=path.join(process.cwd(),'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences');
const p=fs.readFileSync(path.join(dir,'🧭️cell-address/🦀️.rs'),'utf8'), v=fs.readFileSync(path.join(dir,'../🗣️vocabulary/🦀️.rs'),'utf8'), e=fs.readFileSync(path.join(dir,'🌿️xml-edits/🦀️.rs'),'utf8');
const x=fs.readFileSync(path.join(process.cwd(),'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs'),'utf8');
const section=(source,start,end)=>{let a=source.indexOf(start),b=source.indexOf(end,a); if(a<0||b<0) throw Error(start+' / '+end); return source.slice(a,b)};
const vocab=section(v,'pub fn namespace_scope(', '/// 🧭️ Resolves an attribute qualified name').replaceAll('semio_s_artifact_stdio_xml::schema::snapshot::XmlNode','XmlNode');
const core=section(p,'/// 🧮️ Incremental byte stream','/// 🔤️ Progress for selecting the shared-string index');
const name=section(p,'/// 🏷️ Incrementally splits one XML qualified name','/// 📄️ Resumable selection of the sheetData child');
const attribute=section(p,"/// 🏷️ Resumable selection of a sheet's unqualified name",'/// 📄️ Resumable selection of the first named SpreadsheetML sheet');
const indexCursor=section(p,'/// 🔤️ Progress for selecting the shared-string index',"fn referenced_shared_string<'a>");
const revision=section(p,'fn address_revision_in<','/// 🔗️ Incremental package-root office-document relationship selection');
const address=section(p,'pub fn cell_address_in(', 'pub fn resolve_xlsx_cell_address');
const patchFile=fs.readFileSync(path.join(process.cwd(),'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🌿️patch-view/🦀️.rs'),'utf8');
const patch=section(patchFile,'/// 🌿️ Borrowed coordinate in a sparse effective XML tree.', '#[cfg(test)]')+e.slice(e.indexOf("impl<'a> XmlRevisionView"));
const placement=fs.readFileSync(path.join(dir,'📐️cell-placement/🦀️.rs'),'utf8');
const anchor=section(placement,'pub fn cell_anchor_diff(', '#[cfg(test)]');
const replace=(s,a,b)=>{if(!s.includes(a)) throw Error('missing integration seam: '+a); return s.replace(a,b)};
const index=fs.readFileSync(path.join(dir,'🧭️cell-address/🔤️shared-string-index/🦀️.rs'),'utf8').split('#[cfg(test)]')[0].replace(/^\/\/!.*\n/,'').replace('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;', 'use super::XmlNode;');
const table=fs.readFileSync(path.join(dir,'🧭️cell-address/🔤️shared-string-table/🦀️.rs'),'utf8').replace(/^\/\/!.*\n/,'').replace('use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;', 'use super::RelationshipTargetCursor;');
let result=fs.readFileSync(path.join(base,'xlsx-patched-address-harness.rs'),'utf8'); result=result.slice(0,result.indexOf('#[cfg(test)] mod tests'))+fs.readFileSync(path.join(base,'xlsx-staged-header-address-tests.rs'),'utf8');
result=replace(result,'attributes: Option<()>','attributes: Option<XmlAttributesDiff>');
const model=`#[derive(Clone, Debug, Default)] pub struct XmlAttributesDiff { removed: Vec<String>, modified: Vec<XmlAttrModified>, added: Vec<XmlAttrAdded>, order: Vec<String> }
#[derive(Clone, Debug)] pub struct XmlAttrModified { name: String, value: String }
#[derive(Clone, Debug)] pub struct XmlAttrAdded { name: String, value: String }
#[derive(Debug)] pub struct MutationApplyError { code: &'static str, message: &'static str }
impl MutationApplyError { fn new(code: &'static str, message: &'static str) -> Self { Self { code,message } } }
type MutationApplyResult<T> = Result<T, MutationApplyError>;
`+section(x,'fn validate_xml_attrs(', '// 🚫️async: E1 pure codec/computation helper')+section(x,'fn apply_attrs_diff(', '// 🚫️async: E1 pure codec/computation helper')+anchor;
result=replace(result,'pub struct Document {',model+'\npub struct Document {');
for(const [key,value] of Object.entries({VOCAB:vocab,CORE:core,NAME:name,ATTRIBUTE:attribute,INDEX_CURSOR:indexCursor,REVISION:revision,ADDRESS:address,PATCH:patch,INDEX:index,TABLE:table})) result=replace(result,'/* '+key+' */',value);
fs.mkdirSync(path.join(base,'🗑️generated'),{recursive:true}); fs.writeFileSync(path.join(base,'🗑️generated/staged-header-address.rs'),result);

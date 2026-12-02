import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const base=path.dirname(fileURLToPath(import.meta.url)); const xml=fs.readFileSync(path.join(process.cwd(),'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs'),'utf8');
const section=(start,end)=>{let a=xml.indexOf(start),b=xml.indexOf(end,a); if(a<0||b<0) throw Error(start);return xml.slice(a,b)};
const validate=section('fn validate_xml_attrs(', '// 🚫️async: E1 pure codec/computation helper');
const apply=section('fn apply_attrs_diff(', '// 🚫️async: E1 pure codec/computation helper');
const draft=fs.readFileSync(path.join(base,'xlsx-shallow-header-draft.rs'),'utf8').replace(/^\/\/!.*\n/,'');
const harness=fs.readFileSync(path.join(base,'xlsx-shallow-header-harness.rs'),'utf8').replace('/* VALIDATE */',validate).replace('/* APPLY */',apply).replace('/* DRAFT */',draft);
fs.mkdirSync(path.join(base,'🗑️generated'),{recursive:true});fs.writeFileSync(path.join(base,'🗑️generated/shallow-header.rs'),harness);

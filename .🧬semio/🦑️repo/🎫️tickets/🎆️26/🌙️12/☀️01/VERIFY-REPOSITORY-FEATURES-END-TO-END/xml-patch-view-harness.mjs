import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const base=path.dirname(fileURLToPath(import.meta.url)); const xml=path.join(process.cwd(),'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff'); const diff=fs.readFileSync(path.join(xml,'🦀️.rs'),'utf8');
const section=(start,end)=>{let a=diff.indexOf(start),b=diff.indexOf(end,a);if(a<0||b<0)throw Error(start);return diff.slice(a,b)};
const validate=section('fn validate_xml_attrs(', '// 🚫️async: E1 pure codec/computation helper'), attrs=section('fn apply_attrs_diff(', '// 🚫️async: E1 pure codec/computation helper');
const source=fs.readFileSync(path.join(xml,'🌿️patch-view/🦀️.rs'),'utf8').replace(/^\/\/!.*\n/,'');
let harness=fs.readFileSync(path.join(base,'xml-patch-view-harness.rs'),'utf8').replace('/* VALIDATE */',validate).replace('/* ATTRS */',attrs).replace('/* SOURCE */',source); fs.mkdirSync(path.join(base,'🗑️generated'),{recursive:true});fs.writeFileSync(path.join(base,'🗑️generated/xml-patch-view.rs'),harness);

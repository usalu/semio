const fs = require('fs'), path = require('path');
const name = 'semio-s-artifact-stdio-xml-snapshot', writer = name + '-writer', document = name + '-document';
const ref = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock';
const rows = s => s.split(/(?=^\[\[package\]\]$)/m);
const packageName = s => /^name = "([^"]+)"$/m.exec(s)?.[1];
const reference = rows(fs.readFileSync(ref,'utf8')).find(s => packageName(s) === writer);
if (!reference) throw Error('missing resolved writer');
const production = reference.replace(/^ "semio-framework-job",\n/m,'').replace(/^ "semio-s-artifact-stdio-xml-snapshot",\n/m,'');
const result = [];
function walk(d) { for (const e of fs.readdirSync(d,{withFileTypes:true})) { const p=path.join(d,e.name); if(e.isDirectory()) { if(!['.cache','node_modules','target','.git'].includes(e.name)) walk(p); } else if(e.name==='Cargo.lock') { const original=fs.readFileSync(p,'utf8'); if(p===ref || !original.includes(`name = "${name}"`)) continue; let parts=rows(original), owner=parts.find(s=>packageName(s)===name), existing=parts.find(s=>packageName(s)===writer); if(!owner || !parts.some(s=>packageName(s)===document)) throw Error('incomplete graph '+p); if(existing) { if(!owner.includes(` "${writer}",`)) throw Error('existing writer without edge '+p); continue; } if(!owner.includes(` "${document}",`)) throw Error('missing document edge '+p); const changed=owner.replace(` "${document}",`,` "${document}",\n "${writer}",`); if(changed===owner) throw Error('edge insertion failed '+p); parts[parts.indexOf(owner)]=changed; const at=parts.findIndex(s=>{const n=packageName(s);return n && n>writer}); parts.splice(at<0?parts.length:at,0,production); if(fs.readFileSync(p,'utf8')!==original) throw Error('lock changed '+p); fs.writeFileSync(p,parts.join('')); result.push(p); } } }
walk('✏️s'); walk('🌎️hub'); console.log(JSON.stringify(result));

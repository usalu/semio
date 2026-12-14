import fs from 'node:fs';
import crypto from 'node:crypto';
const base = new URL('.', import.meta.url);
const v = JSON.parse(fs.readFileSync(new URL('ifc2x3-writer-bound.vectors.json',base)));
const index = JSON.parse(fs.readFileSync(new URL('🗑️generated/'+v.canonical,base)));
let source;
for (const [dir] of [...index.deltas].reverse()) {
 const root = new URL('🗑️generated/'+dir+'/',base);
 const rows = JSON.parse(fs.readFileSync(new URL('updates.json',root)));
 const row = rows.find(row=>row[0].endsWith('ifc/🧰️writer/🦀️.rs'));
 if(row) { if(row[3]!==v.writer_sha256) throw Error('writer predecessor changed'); source=fs.readFileSync(new URL('objects/'+row[3],root),'utf8'); break; }
}
if(!source || crypto.createHash('sha256').update(source).digest('hex')!==v.writer_sha256) throw Error('writer digest');
const body=(name)=>{const a=source.indexOf('struct '+name+' {');if(a<0) throw Error(name);return source.slice(a,source.indexOf('}',a)+1)};
const writer=body('OriginalIfcWriterStart');
const staticDonor=body('OriginalIfcStaticDonor'); const simpleDonor=body('OriginalIfcSimpleDonor');
for (const [b,n] of [[staticDonor,3],[simpleDonor,5]]) for(const x of ['name: String','texts: [Option<String>; '+n+']','references: Vec<V>','arguments: Vec<V>','entities: Option<Vec<(String, Vec<V>)>>']) if(!b.includes(x)) throw Error('missing '+x);
if(!staticDonor.includes('name_progress: usize') || !simpleDonor.includes('text_index: usize')) throw Error('missing usize');
const count=(n)=>{let k=0;for(const m of writer.matchAll(new RegExp('(?:[a-z_]+): (\\[)?Option<OriginalIfc'+n+'Donor>(?:; (\\d+)\\])?','g'))) k+=m[1]?Number(m[2]):1;return k};
const a=count('Static'), b=count('Simple'); if(a!==v.static_count||b!==v.simple_count) throw Error('unexpected counts '+a+' '+b);
const min=(f)=>24*f.string+24*f.optional_strings+24*f.vectors+24*f.optional_vectors+8*f.usize;
const total=a*min(v.static_fields)+b*min(v.simple_fields); if(total!==v.expected_minimum_64bit||total<=v.grant_bytes) throw Error('bound');
console.log(JSON.stringify({static:a,simple:b,minimum:total,grant:v.grant_bytes,writer:v.writer_sha256}));

import { readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
const root=resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage','../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage');
for (const name of readdirSync(root)) { try { const file=join(root,name,'🧬️schema','🔣️.json'); const x=JSON.parse(readFileSync(file,'utf8')); const v=JSON.stringify(x.definitions?.Protocol?.const); if(v?.includes('fixed.dmg')) console.log(file,v.slice(0,2000)); } catch {} }

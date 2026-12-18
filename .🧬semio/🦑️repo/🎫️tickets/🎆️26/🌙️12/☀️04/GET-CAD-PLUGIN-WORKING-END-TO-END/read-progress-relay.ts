import {readFileSync,readdirSync} from 'node:fs'; import {join} from 'node:path';
const root='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident';
const f=join(root,'🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs');const lines=readFileSync(f,'utf8').split('\n');console.log(f,lines.slice(175,250).map((s,i)=>`${i+176} ${s}`).join('\n'));for(let i=0;i<lines.length;i++)if(/onProgress\?\.\(/.test(lines[i]))console.log('CALL',i+1,lines.slice(Math.max(0,i-2),i+3).join('\n'));

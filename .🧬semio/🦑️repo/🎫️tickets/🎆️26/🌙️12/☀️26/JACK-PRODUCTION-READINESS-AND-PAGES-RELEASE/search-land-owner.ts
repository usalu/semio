import {readFile} from 'node:fs/promises';
const root=process.cwd();
for(const dir of ['🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build']) for await(const path of new Bun.Glob('**/*.ts').scan({cwd:`${root}/${dir}`,onlyFiles:true})){if(path.includes('🧪️tests/'))continue;const data=await readFile(`${root}/${dir}/${path}`,'utf8').catch(()=> '');const lines=data.split('\n');for(let i=0;i<lines.length;i++) if(/sizeGateRequestV1|typecheckHeapMegabytesV1|SEMIO_LAND_REMOTE/i.test(lines[i])) console.log(`${dir}/${path}:${i+1}: ${lines[i].slice(0,450)}`);}

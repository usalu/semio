import {readFile,readdir,stat} from 'node:fs/promises';
const root=process.cwd();
const run=`${root}/.cache/f/runs/20261228T025720971Z-18852-t8skif`;
for(const name of await readdir(run)){const p=`${run}/${name}`; const s=await stat(p); console.log('RUN',name,s.size);if(name==='output.log'){let lines=(await readFile(p,'utf8')).split('\n');console.log(lines.filter(x=>/gate|typescript|7390|receipt|typecheck|config/i.test(x)&&!x.includes('[capacity]')).slice(-35).map(x=>x.slice(0,600)).join('\n')); console.log('LAST',lines.slice(-3).map(x=>x.slice(0,600)));}}
for (const name of ['flow-direct-authority-audit.md','remote-gate-audit.md','fleet-offload-audit.md']) {try {console.log('AUDIT',name,(await readFile(`${import.meta.dir}/${name}`,'utf8')).slice(0,10000));} catch {}}
console.log('root dirs',await readdir(root));
console.log('jn ticket entries',(await readdir(`${import.meta.dir}/🗑️generated`)).filter(x=>/^(jn|.*typecheck)/i.test(x)).slice(0,100));
for await(const p of new Bun.Glob('**/*').scan({cwd:`${import.meta.dir}/🗑️generated/jn`,onlyFiles:true})) console.log('JN',p);
for(const name of ['jn-lsp-lock-receipt.json','jn-stage-lock.log','jn-lsp.log']){const f=await readFile(`${import.meta.dir}/🗑️generated/${name}`,'utf8').catch(()=> '');console.log(name,f.slice(-1000));}

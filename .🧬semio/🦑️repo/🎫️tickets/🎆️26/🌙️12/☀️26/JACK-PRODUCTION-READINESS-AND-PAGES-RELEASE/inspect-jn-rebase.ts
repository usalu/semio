import{readFile,readdir,stat}from'node:fs/promises';import{createHash}from'node:crypto';
const d=import.meta.dir+'/🗑️generated';for(const n of ['jack-live-preview-landing.log','jn-landing.log']){const s=await readFile(`${d}/${n}`,'utf8').catch(()=> '');console.log('LOG',n,'bytes',s.length,'TAIL',s.slice(-6000));}
for(const p of ['jn','jn/tree','jn/base']){try{console.log('DIR',p,await readdir(`${d}/${p}`));}catch{}}
for await(const p of new Bun.Glob('**/*').scan({cwd:`${d}/jn`,onlyFiles:true})){if(/Cargo.lock|manifest|changeset/i.test(p)){const b=await readFile(`${d}/jn/${p}`);console.log('FILE',p,b.length,createHash('sha256').update(b).digest('hex'));}}
const stage=JSON.parse(await readFile(`${d}/jn/stage.json`,'utf8'));console.log('STAGE',JSON.stringify(stage));

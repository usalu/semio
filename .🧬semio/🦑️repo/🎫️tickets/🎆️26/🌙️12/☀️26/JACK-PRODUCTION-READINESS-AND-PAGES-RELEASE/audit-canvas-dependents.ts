import{readFile,readdir}from'node:fs/promises';
const root=process.cwd(),dir='🧰️framework/🛍️products/💻️os/🔨️modules';
for await(const p of new Bun.Glob('**/{Cargo.toml,📋️project.json}').scan({cwd:`${root}/${dir}`,onlyFiles:true})){if(!/surface|editor|graph|flow/i.test(p))continue;const s=await readFile(`${root}/${dir}/${p}`,'utf8');const lines=s.split('\n');for(let i=0;i<lines.length;i++)if(/canvas|^name\s*=|"name"|wasm/i.test(lines[i]))console.log(`${dir}/${p}:${i+1}: ${lines[i].slice(0,250)}`);}
const t=import.meta.dir;for(const name of await readdir(t)){if(!name.endsWith('.md'))continue;const l=(await readFile(`${t}/${name}`,'utf8')).split('\n');for(let i=0;i<l.length;i++)if(/surface.{0,80}(geometr|checks|tests)|(?:geometr|checks|tests).{0,80}surface/i.test(l[i]))console.log(`REPORT ${name}:${i+1}: ${l[i].slice(0,600)}`);}
for(const name of await readdir(`${t}/🗑️generated`)){if(!/surface|geometry/i.test(name))continue;console.log('GEN',name);}

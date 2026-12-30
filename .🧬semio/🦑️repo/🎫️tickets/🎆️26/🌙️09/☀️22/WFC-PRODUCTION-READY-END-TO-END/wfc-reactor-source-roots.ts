import {readdir,readFile,writeFile} from 'node:fs/promises';
import {dirname,join,relative,resolve} from 'node:path';

const root=process.cwd(),plugin=resolve(root,'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'),rows:{name:string;directory:string;entry:string;features:string[]}[]=[];
async function visit(directory:string):Promise<void>{
 for(const item of await readdir(directory,{withFileTypes:true})){
  const path=join(directory,item.name);
  if(item.isDirectory())await visit(path);
  else if(item.name==='Cargo.toml'){
   const manifest=Bun.TOML.parse(await readFile(path,'utf8')) as any;
   if(typeof manifest.package?.name!=='string'||typeof manifest.lib?.path!=='string')continue;
   rows.push({name:manifest.package.name,directory:relative(root,dirname(path)),entry:relative(root,resolve(dirname(path),manifest.lib.path)),features:[]});
  }
 }
}
for(const directory of ['⚛️reactor','🧵️instance'])await visit(join(plugin,directory));
rows.sort((a,b)=>a.name.localeCompare(b.name));
await writeFile(process.argv[2]!,JSON.stringify(rows,null,2));
console.log(`Sample roots: ${rows.length}`);

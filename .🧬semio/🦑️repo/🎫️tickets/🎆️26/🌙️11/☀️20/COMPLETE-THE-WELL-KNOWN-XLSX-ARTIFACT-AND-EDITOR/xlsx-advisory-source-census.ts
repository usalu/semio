import {resolve,dirname,join} from 'node:path';
const root=process.cwd();
const {readRustSourceClosureV1}=await import(resolve('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts'));
const base=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx');
const cfg=['target_arch="wasm32"','target_os="wasi"','target_env="p2"','target_family="wasm"','target_pointer_width="32"','target_endian="little"','panic="abort"','debug_assertions'];
for await(const path of new Bun.Glob('**/Cargo.toml').scan({cwd:base,absolute:true})){
 const m=Bun.TOML.parse(await Bun.file(path).text()) as any;if(!m.package?.name||!m.lib?.path)continue;
 const generated=[];try{const inputs=await readRustSourceClosureV1([resolve(dirname(path),m.lib.path)],root,cfg,async p=>{const f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null},{manifestDirectory:dirname(path),generated:(p,o)=>generated.push(p)});
 const row={name:m.package.name,files:inputs.length+generated.length,bytes:inputs.reduce((n,x)=>n+x.bytes,0),lines:inputs.reduce((n,x)=>n+x.activeLines,0),generated:generated.length};if(row.lines>=3400||row.bytes>=220000||row.files>=28)console.log(JSON.stringify(row));
 }catch(e){console.log(JSON.stringify({name:m.package.name,error:String(e)}));}
}

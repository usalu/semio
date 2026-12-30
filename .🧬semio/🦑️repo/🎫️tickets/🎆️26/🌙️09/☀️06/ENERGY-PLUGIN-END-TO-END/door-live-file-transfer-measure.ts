import {readFile} from 'node:fs/promises';import {resolve,dirname} from 'node:path';
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
const root=process.cwd();const manifest=resolve(root,'✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/📦️packages/🦀️rust/Cargo.toml');
const data=Bun.TOML.parse(await Bun.file(manifest).text()) as any;const directory=dirname(manifest);
const cfg=['target_arch=wasm32','target_os=wasi','target_env=p2','target_family=wasm','target_vendor=unknown','target_pointer_width=32','target_endian=little','panic=abort',...['8','16','32','64','ptr'].map(x=>'target_has_atomic='+x)];
const files=await readRustSourceClosureV1([resolve(directory,data.lib.path)],root,cfg,async path=>{try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==='ENOENT')return null;throw e;}},{manifestDirectory:directory,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
console.log(JSON.stringify({name:data.package.name,counts:rustSourceCountsV1(files)}));

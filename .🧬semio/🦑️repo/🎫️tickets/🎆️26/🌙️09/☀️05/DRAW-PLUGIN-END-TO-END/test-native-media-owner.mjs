import {dirname,join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url));
const lawPath=join(ticket,'native-media-owner-contract.json'),law=await Bun.file(lawPath).json();if(JSON.stringify(law.phases)!==JSON.stringify(law.ownerPhases)||law.operation.length!==16||law.sequence!==31)throw Error('invalid neutral owner fixture');
const path=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎞️original-media/🦀️.rs');
let source=await Bun.file(path).text();const diff=await Bun.file(join(ticket,'native-media-effect-owner.DRAFT.patch')).text();
const record=diff.split(/^--- /m).find(item=>item.startsWith('a/')&&item.split('\n')[0].endsWith('🎞️original-media/🦀️.rs'));if(!record)throw Error('missing media owner overlay');
for(const hunk of record.split(/^@@ [^\n]*\n/m).slice(1)){
 const rows=hunk.split('\n').filter(line=>line.startsWith(' ')||line.startsWith('-')||line.startsWith('+'));
 const before=rows.filter(line=>!line.startsWith('+')).map(line=>line.slice(1)).join('\n'),after=rows.filter(line=>!line.startsWith('-')).map(line=>line.slice(1)).join('\n');
 if(source.split(before).length!==2)throw Error('media source changed');source=source.replace(before,after);
}
source='mod media {\n'+source.replace(/^\/\/!.*\n/,'')+'\n'+await Bun.file(join(ticket,'native-media-owner-law.rs')).text()+'\n}';
const lane=resolve('.cache/b/r/m/u/l/pf4b90/debug/build'),dirs=new Set(),artifacts=new Map();
for await(const p of new Bun.Glob('**/*.{rlib,rmeta,dylib}').scan({cwd:lane,absolute:true})){dirs.add(dirname(p));artifacts.set(p.split('/').at(-1),p)}
const deps={semio_framework:'e35f7ebee020c378',semio_framework_async:'55d45d6432ec03f2',serde_json:'f02f1cc8e28e2438'};
const args=Object.entries(deps).flatMap(([name,hash])=>['--extern',`${name}=${artifacts.get(`lib${name}-${hash}.rmeta`)}`,'--extern',`${name}=${artifacts.get(`lib${name}-${hash}.rlib`)}`]);
const rust=Bun.spawnSync(['rustup','which','--toolchain','nightly-2026-07-20','rustc']);if(rust.exitCode!==0)throw Error('pinned compiler unavailable');
const output=join(ticket,'🗑️generated/native-media-owner-law');const child=Bun.spawn([new TextDecoder().decode(rust.stdout).trim(),'--edition=2021','--test','-Awarnings','-','-o',output,...args,...[...dirs].flatMap(d=>['-L',`dependency=${d}`])],{env:{...process.env,NATIVE_MEDIA_OWNER_LAW:lawPath},stdin:'pipe',stdout:'inherit',stderr:'inherit'});child.stdin.write(source);child.stdin.end();if(await child.exited)process.exit(1);process.exit(await Bun.spawn([output],{stdout:'inherit',stderr:'inherit'}).exited);

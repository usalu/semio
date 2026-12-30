import {spawn} from 'node:child_process';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync,readdirSync,statfsSync,writeFileSync} from 'node:fs';
import {homedir} from 'node:os';
import {delimiter,join,resolve} from 'node:path';
import {landBaseProblemsV1,landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
import {landBuildOverlayV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts';
import {landOverlayBaseV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🏠️overlay-base/🟦️.ts';
import {stagePoolFinishedV1,STAGE_POOL_POLICY_V1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🎰️pool/🟦️.ts';
import {withStageOverlayV1,stageOverlayLockV1,STAGE_RUN_PROTOCOL_V1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts';
const [stageName = 'jl', owner = 'jack', output = 'jack-parent-pool'] = process.argv.slice(2);
if (!/^j[a-z]$/u.test(stageName) || !['jack', 'framework', 'lsp'].includes(owner) || !/^[a-z0-9-]+$/u.test(output)) {
 throw Error('Expected <stage> <jack|framework|lsp> <output>');
}
const jack='✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack';
const root=resolve('.'),gen=join(import.meta.dirname,'🗑️generated'),stage=join(gen,stageName),
 workspace=owner==='framework'?'🧰️framework':owner==='lsp'?join(jack,'🔨️modules','🧠️lsp'):jack,
 manifest=join(workspace,'Cargo.toml'),lock=join(workspace,'Cargo.lock'),tool='rust-toolchain.toml',
 hash=(b:Uint8Array)=>createHash('sha256').update(b).digest('hex'),sha=(p:string)=>hash(readFileSync(p)),
 free=()=>{const s=statfsSync(root);return Number(s.bavail)*Number(s.bsize)},
 lockSeed=owner==='lsp'?join(stage,'tree',lock):lock,seed=sha(lockSeed),liveLock=()=>existsSync(lock)?sha(lock):null,
 liveLockPin=liveLock(),
 toolpin=sha(tool),stagepin=sha(join(stage,'stage.json'));
if(free()<1024**3)throw Error('metadata reserve unavailable');const base=landOverlayBaseV1(root,process.env),pool=join(base,STAGE_POOL_POLICY_V1.prefix+'0');const release=stageOverlayLockV1(pool);try{if(!stagePoolFinishedV1(root,pool,STAGE_RUN_PROTOCOL_V1.realFolders,STAGE_RUN_PROTOCOL_V1.realSuffix))throw Error('pool-0 is not a finished warm slot')}finally{release()}
const check=()=>{if(sha(lockSeed)!==seed||liveLock()!==liveLockPin||sha(tool)!==toolpin||sha(join(stage,'stage.json'))!==stagepin)throw Error('live lock/tool/stage drift');const problems=landBaseProblemsV1(root,landChangesetV1(stage));if(problems.length)throw Error('stage base drift '+JSON.stringify(problems))};check();const build:typeof landBuildOverlayV1=async (...args)=>{if(!args[3]?.warm)throw Error('cold overlay refused before build');return landBuildOverlayV1(...args)};
await withStageOverlayV1({root,directory:stage,files:[],language:'en',environment:process.env,notice:console.log},{pool:{...STAGE_POOL_POLICY_V1,count:1},build},async (overlay,changeset)=>{
 if(overlay!==pool||free()<1024**3)throw Error('pool identity or disk reserve failed');check();if(sha(join(overlay,lock))!==seed||sha(join(overlay,tool))!==toolpin)throw Error('overlay seed drift');for(const e of changeset.entries)if(e.op==='write'&&hash(readFileSync(join(overlay,e.path)))!==hash(changeset.bytes.get(e.path)!))throw Error('staged overlay differs '+e.path);
 const cfg:any=Bun.TOML.parse(readFileSync(join(overlay,tool),'utf8')),toolroot=join(homedir(),'.rustup/toolchains'),installed=readdirSync(toolroot).filter(x=>x.startsWith(cfg.toolchain.channel+'-'));if(installed.length!==1)throw Error('pinned toolchain not unique');const bin=join(toolroot,installed[0],'bin'),cargo=join(bin,process.platform==='win32'?'cargo.exe':'cargo'),env={...process.env,PATH:bin+delimiter+process.env.PATH,RUSTC:join(bin,process.platform==='win32'?'rustc.exe':'rustc'),RUSTC_WRAPPER:'',CARGO_BUILD_RUSTC_WRAPPER:'',CARGO_HOME:join(homedir(),'.cargo')};
 const run=async(locked:boolean,online=false)=>{const args=['metadata',...(!online?['--offline']:[]),...(locked?['--locked']:[]),'--format-version','1','--filter-platform','wasm32-unknown-unknown','--manifest-path',manifest];console.log('cargo',args.join(' '));const p=spawn(cargo,args,{cwd:overlay,env,stdio:['ignore','pipe','pipe']}),out:Buffer[]=[],err:Buffer[]=[];p.stdout.on('data',x=>out.push(x));p.stderr.on('data',x=>err.push(x));let low=false;const timer=setInterval(()=>{if(free()<1024**3){low=true;p.kill('SIGINT')}},2000);try{const code=await new Promise<number|null>((ok,fail)=>{p.on('error',fail);p.on('close',ok)}),stderr=Buffer.concat(err).toString();if(stderr)console.log(stderr);if(code!==0||low)throw Error('metadata failed '+code+(low?' disk reserve':'')+' '+stderr);return JSON.parse(Buffer.concat(out).toString())}finally{clearInterval(timer)}};
 const before=readFileSync(join(overlay,lock)),rows=(p:any)=>p.package.filter((x:any)=>x.source).map((x:any)=>JSON.stringify([x.name,x.version,x.source,x.checksum??null])).sort();let meta:any;try{meta=await run(false)}catch(e){if(!String(e).includes('failed to download `'))throw e;const old:any=Bun.TOML.parse(before.toString()),candidate:any=Bun.TOML.parse(readFileSync(join(overlay,lock),'utf8'));if(JSON.stringify(rows(old))!==JSON.stringify(rows(candidate)))throw Error('registry change prevents online locked metadata');meta=await run(true,true)}
 const after=readFileSync(join(overlay,lock)),old:any=Bun.TOML.parse(before.toString()),next:any=Bun.TOML.parse(after.toString()),key=(x:any)=>JSON.stringify([x.name,x.version,x.source??null]),index=(a:any[])=>new Map(a.map(x=>[key(x),x])),a=index(old.package),b=index(next.package),changes=[...new Set([...a.keys(),...b.keys()])].sort().flatMap(k=>JSON.stringify(a.get(k))===JSON.stringify(b.get(k))?[]:[{identity:JSON.parse(k),before:a.get(k)??null,after:b.get(k)??null}]),registry=changes.filter(x=>x.identity[2]!==null);
 const local=meta.packages.filter((p:any)=>p.source===null).map((p:any)=>p.manifest_path);for(const path of local){if(!path.startsWith(overlay+'/'))throw Error('local source escaped overlay '+path);const relative=path.slice(overlay.length+1),expected=changeset.bytes.get(relative)??readFileSync(join(root,relative));if(hash(readFileSync(path))!==hash(expected))throw Error('local manifest differs '+relative)}
 if(registry.length)throw Error('registry change; candidate is not accepted: '+JSON.stringify(registry));
 await run(true);check();
 const result={overlay,cargo,stage:stagepin,seed:hash(before),candidate:hash(after),localManifests:local.length,changes,registryChanges:registry};
 writeFileSync(join(gen,`${output}-Cargo.lock`),after,{flag:'wx'});
 writeFileSync(join(gen,`${output}-lock-receipt.json`),JSON.stringify(result,null,2)+'\n',{flag:'wx'});
 console.log(JSON.stringify({seed:result.seed,candidate:result.candidate,local:local.length,changes:changes.length,registryChanges:registry.length,locked:true}));
});

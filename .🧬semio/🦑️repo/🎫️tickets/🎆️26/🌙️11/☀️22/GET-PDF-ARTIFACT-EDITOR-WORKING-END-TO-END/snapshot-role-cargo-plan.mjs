import { readFileSync, existsSync } from 'node:fs';
import { resolve, join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url)),name=process.argv[2];
if(!/^[a-z][a-z0-9-]{0,20}$/.test(name??'')||process.argv.length!==3)throw Error('Usage: snapshot-role-cargo-plan.mjs <unused evidence basename>');
const area=join(ticket,'🗑️generated'),captures=['check','unit','editor'].map(x=>join(area,name+'-'+x+'.json'));
if(captures.some(existsSync))throw Error('Evidence capture basename already exists');
const config=readFileSync(join(ticket,'component-profile.txt'),'utf8').trim().split(/\r?\n/).flatMap(x=>['--config',x]);
const pdf='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml', target=['--lib','--target','wasm32-wasip2'];
const head=capture=>['repo','cargo','--store=shared','--configuration=prototype','--parallelism=1','--capture='+capture,'--'];
const commands=[
 {name:'typecheck',argv:[...head(captures[0]),'check','--locked','--manifest-path',pdf,'-p','semio-s-artifact-stdio-pdf-receive','-p','semio-s-artifact-stdio-pdf-snapshot-2',...target,...config]},
 {name:'snapshot-codegen',argv:[...head(captures[1]),'build','--locked','--manifest-path',pdf,'-p','semio-s-artifact-stdio-pdf-snapshot-2',...target,...config]},
 {name:'exact-editor',argv:[...head(captures[2]),'build','--locked','--manifest-path','🌎️hub/Cargo.toml','-p','semio-hub-stdio-pdf-1-7-editor-prototype-component',...target,...config]}
];
console.log(JSON.stringify({version:1,mode:'plan-only',workingDirectory:resolve('.'),environment:{CARGO_UNSTABLE_FEATURE_UNIFICATION:'true',CARGO_RESOLVER_FEATURE_UNIFICATION:'selected'},commands,warning:'Does not execute. Requires coordinated candidate, repository-owned current lockfiles, source and capacity admission.'},null,2));

import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
import {parsePatch,applyPatch} from 'diff';
const dir=dirname(fileURLToPath(import.meta.url)),cut='/Users/ueli/.l/3f08/c/159c5b290851';
const files=new Map<string,string>();
for(const name of ['central-air-native-assembly.patch','gbxml-test-isolation-draft.patch'])for(const patch of parsePatch(readFileSync(resolve(dir,name),'utf8'))){
 const dest=patch.newFileName!.replace(/^b\//,'');const old=patch.oldFileName==='/dev/null'?'':files.get(dest)??readFileSync(resolve(cut,patch.oldFileName!.replace(/^a\//,'')),'utf8');const next=applyPatch(old,patch);assert.notEqual(next,false,dest);files.set(dest,next as string);
}
const tests=[...files].filter(([p])=>p.endsWith('🧪️tests/🔬️unit/🦀️.rs'));
assert.equal(tests.length,2);
for(const [path,updated] of tests){
 const original=readFileSync(resolve(cut,path),'utf8');
 const fns=(s:string)=>[...s.matchAll(/^\s*(?:async\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(/gm)].map(x=>x[1]);
 assert.deepEqual(fns(updated),fns(original),`test functions changed: ${path}`);
}
const gb=tests.find(([path])=>path.includes('gbxml'))!;
const literal=[...gb[1].matchAll(/include_str!\("([^"\n]*🌿️gbxml\/[^"\n]+\/gbxml\.xml)"\)/gu)].map(x=>x[1]!);
assert.equal(literal.length,3);const digests=literal.map(path=>{const data=readFileSync(resolve(dirname(resolve(cut,gb[0])),path));return createHash('sha256').update(data).digest('hex')});assert.equal(new Set(digests).size,3);
for(const [index,name] of ['🏠️box','🧱️stack','🏘️zoning'].entries())assert(literal[index]!.includes(name));
console.log(`PASS all functions in ${tests.length} migrated suites and three distinct exact-cut gbXML literal fixtures`);

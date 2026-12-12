import {plugin} from 'bun';
import {readFileSync} from 'node:fs';
import {relative,resolve} from 'node:path';
const root=process.cwd(),ticket=import.meta.dir,diff=readFileSync(resolve(ticket,'compact-integration.patch'),'utf8').split('\n');
const changed=diff.filter(line=>line.startsWith('--- a/')&&line.endsWith('.ts')).map(line=>resolve(root,line.slice(6)));
const filter=new RegExp('^(?:'+changed.map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')).join('|')+')$');
function patched(path:string){let source=readFileSync(path,'utf8');const name=relative(root,path);let at=diff.indexOf('--- a/'+name);if(at<0)return undefined;at+=2;while(at<diff.length&&!diff[at]!.startsWith('--- ')){if(!diff[at]!.startsWith('@@ ')){at++;continue;}at++;const old:string[]=[],next:string[]=[];while(at<diff.length&&!diff[at]!.startsWith('@@ ')&&!diff[at]!.startsWith('--- ')){const line=diff[at++]!;if(line.startsWith(' ')){old.push(line.slice(1));next.push(line.slice(1));}else if(line.startsWith('-'))old.push(line.slice(1));else if(line.startsWith('+'))next.push(line.slice(1));else if(line==='')break;}const before=old.join('\n'),after=next.join('\n');if(source.split(before).length!==2)throw Error('Staged preimage mismatch: '+name);source=source.replace(before,after);}return source;}
plugin({name:'ticket-staged-compaction',setup(build){
 build.onResolve({filter:/🧾️compact\/🟦️\.ts$/},()=>({path:resolve(ticket,'compact-result-contract.ts')}));
 build.onLoad({filter},args=>{const contents=patched(args.path);if(contents===undefined)throw Error('Missing staged source: '+args.path);return {contents,loader:args.path.endsWith('.json')?'json':'ts'};});
}});

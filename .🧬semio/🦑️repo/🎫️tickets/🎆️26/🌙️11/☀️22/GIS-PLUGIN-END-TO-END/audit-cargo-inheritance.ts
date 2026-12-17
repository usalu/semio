import {execFileSync} from 'node:child_process';
import {readFileSync,appendFileSync} from 'node:fs';
import {dirname,relative,resolve} from 'node:path';
const root=process.cwd();
const files=execFileSync('rg',['--files','-g','Cargo.toml','-g','!.git','-g','!.cache','-g','!node_modules','-g','!🗑️generated'],{maxBuffer:20_000_000}).toString().trim().split('\n');
const docs=new Map<string,any>(), errors:string[]=[];
for(const f of files)try{docs.set(resolve(f),Bun.TOML.parse(readFileSync(f,'utf8')))}catch(e){errors.push(`${f}: ${e}`)}
const owners=new Map([...docs].filter(([,d])=>d.workspace).map(([p,d])=>[dirname(p),d.workspace]));
const rows:{owner:string,member:string,kind:string,key:string,confidence:string}[]=[];
for(const [path,doc] of docs){
 if(!doc.package)continue;
 const dir=dirname(path); let owner=doc.package.workspace?resolve(dir,doc.package.workspace):dir;
 if(!doc.package.workspace)while(!owners.has(owner)&&owner!==dirname(owner))owner=dirname(owner);
 const ws=owners.get(owner); if(!ws)continue;
 const rel=relative(owner,dir).replaceAll('\\','/');
 const match=(patterns:string[])=>patterns.some(p=>new Bun.Glob(p.replace(/\/$/, '')).match(rel));
 const confidence=dir===owner||match(ws.members??[])?'explicit':'candidate';
 if(match(ws.exclude??[]))continue;
 const check=(section:any,kind:string)=>{for(const [key,value] of Object.entries(section??{}))if((value as any)?.workspace===true && !(key in (ws.dependencies??{})))rows.push({owner:relative(root,owner)||'.',member:relative(root,path),kind,key,confidence})};
 for(const kind of ['dependencies','dev-dependencies','build-dependencies'])check(doc[kind],kind);
 for(const [target,table] of Object.entries(doc.target??{}))for(const kind of ['dependencies','dev-dependencies','build-dependencies'])check((table as any)[kind],`target.${target}.${kind}`);
 for(const [key,value] of Object.entries(doc.package))if((value as any)?.workspace===true && !(key in (ws.package??{})))rows.push({owner:relative(root,owner)||'.',member:relative(root,path),kind:'package',key,confidence});
}
rows.sort((a,b)=>a.confidence.localeCompare(b.confidence)||a.owner.localeCompare(b.owner)||a.member.localeCompare(b.member));
const report=`\n## Verification ${new Date().toISOString()}\n\nScanned ${docs.size} manifests and ${owners.size} authored workspace tables.\n\n${rows.length?rows.map(r=>`- **${r.confidence}** owner \`${r.owner}\`; member \`${r.member}\`; ${r.kind}: \`${r.key}\``).join('\n'):'No missing inherited declarations found.'}\n\n${errors.length?'Parse errors:\n'+errors.map(e=>'- '+e).join('\n'):'No parse errors.'}\n`;
appendFileSync('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/cargo-inheritance-audit.md',report);
console.log(`manifests=${docs.size} owners=${owners.size} findings=${rows.length} errors=${errors.length}`);

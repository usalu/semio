import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync} from 'node:fs';
import {dirname,resolve,relative} from 'node:path';
const root=process.cwd(), scope='🧰️framework/🔨️modules/🌱️value';
const files=execFileSync('rg',['--files',scope,'-g','Cargo.toml'],{maxBuffer:5_000_000}).toString().trim().split('\n');
const rows:string[]=[], errors:string[]=[]; let targets=0;
for(const file of files)try{
 const doc:any=Bun.TOML.parse(readFileSync(file,'utf8')); if(!doc.lib?.path)continue;
 const target=resolve(dirname(file),doc.lib.path); targets++;
 const lines=readFileSync(target,'utf8').split('\n');
 for(let i=0;i<lines.length;i++)if(/^(?:pub(?:\([^)]*\))?\s+)?use\s+super::|^pub\(super\)/.test(lines[i]))rows.push(`- Manifest \`${file}\`; target \`${relative(root,target)}:${i+1}\`: \`${lines[i].trim()}\``);
}catch(e){errors.push(`${file}: ${e}`)}
writeFileSync('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/value-lib-root-audit.md',`# Value Library Root Audit\n\nScanned ${files.length} manifests and ${targets} authored library paths for unindented top-level parent-scope imports or visibility. This textual check does not establish Rust syntax scope or inspect implicit library paths.\n\n${rows.length?rows.join('\n'):'No matches.'}\n\n${errors.length?'Errors:\n'+errors.map(e=>'- '+e).join('\n'):'No read or parse errors.'}\n`);
console.log(`manifests=${files.length} targets=${targets} matches=${rows.length} errors=${errors.length}`);

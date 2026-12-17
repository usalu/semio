import { build } from 'vite';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync, renameSync, rmSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { inflateSync } from 'node:zlib';
import { execFileSync } from 'node:child_process';
const ticket = import.meta.dirname;
const root = resolve('🎓️teaching/🏛️architecture/🧍️staffage');
const release = join(root,'🌐️site/📦️packages/🟦️typescript/dist/release');
const outDir = resolve(ticket,'🗑️generated/rebundle');
execFileSync(process.execPath,[join(ticket,'verify-release.mjs'),release],{stdio:'inherit'});
const hash = text => createHash('sha256').update(text.replaceAll('\r\n','\n')).digest('hex');
const sources = new Map();
const manifest = JSON.parse(readFileSync(join(root,'🗂️catalog/🔣️.json'),'utf8'));
const folders = new Map(manifest.categories.map(c=>[c.id,c.folder]));
for (const entry of manifest.entries) {
  const dir = join(root,'🗂️catalog',folders.get(entry.category),entry.id);
  sources.set(entry.id+'/realistic',join(dir,'🔣️.json'));
  for (const style of entry.styles) if (style !== 'realistic') sources.set(entry.id+'/'+style,join(dir,'🎭️styles',style,'🔣️.json'));
}
const payloads = new Map();
for (const name of readdirSync(join(release,'assets'))) {
  if (!name.startsWith('🔣') || !name.endsWith('.js')) continue;
  const file = join(release,'assets',name);
  const code = readFileSync(file,'utf8');
  const payload = code.slice(code.indexOf(' = ')+3,code.lastIndexOf(';\n\nexport'));
  let id, marker;
  if (payload.startsWith('JSON.parse(')) {
    const data = JSON.parse(JSON.parse(payload.slice(11,-1)));
    id = data.rendition.asset+'/'+data.rendition.style;
    marker = hash(readFileSync(sources.get(id),'utf8'));
  } else if (payload.startsWith('{"drawings":')) {
    const data = JSON.parse(payload);
    id = JSON.parse(inflateSync(Buffer.from(data.header,'base64')).toString()).id+'/realistic';
    marker = createHash('sha256').update(data.revision+JSON.stringify(data.issues)).digest('hex');
  }
  if (!id) continue;
  if (payloads.has(marker)) throw new Error('Duplicate payload marker '+id);
  payloads.set(marker,file);
}
const used = new Map();
const plugin = {
  name:'reuse-validated-staffage-payloads',
  enforce:'post',
  configResolved(config) {
    const asset = config.plugins.find(p=>p.name==='staffage-asset-payload');
    if (!asset) throw new Error('Missing staffage asset plugin');
    asset.load = function(id) {
      const rendition = id.startsWith('\0staffage-rendition:');
      const prefix = rendition ? '\0staffage-rendition:' : '\0staffage-asset:';
      if (!id.startsWith(prefix)) return null;
      const file = id.slice(prefix.length,-4)+(rendition?'.json':'');
      this.addWatchFile(file);
      const revision = hash(readFileSync(file,'utf8'));
      const marker = rendition ? revision : createHash('sha256').update('sha256:'+revision+'[]').digest('hex');
      if (!payloads.has(marker)) throw new Error('No validated payload for '+file);
      used.set(marker,{file,revision});
      return `export default "STAFFAGE_DEFERRED:${marker}";`;
    };
    asset.generateBundle = undefined;
    asset.writeBundle = undefined;
  },
  generateBundle: { order:'post', handler(_,bundle) {
    for (const chunk of Object.values(bundle)) if (chunk.type==='chunk' && chunk.code.includes('STAFFAGE_DEFERRED:')) chunk.__staffage = true;
  }},
  writeBundle: { order:'post', handler(_,bundle) {
    for (const chunk of Object.values(bundle)) {
      if (!chunk.__staffage) continue;
      const file = join(outDir,chunk.fileName);
      const code = readFileSync(file,'utf8').replace(/"STAFFAGE_DEFERRED:([0-9a-f]{64})"/g,(_,marker)=>{
        const source = used.get(marker);
        if (!source || hash(readFileSync(source.file,'utf8'))!==source.revision) throw new Error('Changed catalog source '+source?.file);
        const old = readFileSync(payloads.get(marker),'utf8');
        return old.slice(old.indexOf(' = ')+3,old.lastIndexOf(';\n\nexport'));
      });
      const temp=file+'.staffage-swap';
      try { writeFileSync(temp,code); renameSync(temp,file); } finally { rmSync(temp,{force:true}); }
    }
  }}
};
await build({configFile:join(root,'🌐️site/🏗️builder/🌐️vite/🟦️.ts'),mode:'release',plugins:[plugin],build:{outDir,emptyOutDir:true,write:true}});
execFileSync(process.execPath,[join(ticket,'verify-release.mjs'),outDir],{stdio:'inherit'});

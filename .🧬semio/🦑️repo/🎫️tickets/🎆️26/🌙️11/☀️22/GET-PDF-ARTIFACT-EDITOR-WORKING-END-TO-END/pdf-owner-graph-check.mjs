import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { resolve, dirname } from 'node:path';
import { compareOwnerSnapshots } from './pdf-owner-graph-compare.mjs';
const { runtimeComponentClosure } = await import(pathToFileURL(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs')).href);
const read = p => JSON.parse(readFileSync(p, 'utf8'));
const pick = (o, keys) => Object.fromEntries(keys.map(k => [k, o?.[k] ?? null]));
const base = '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/';
const ticket = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/';
const kind = 's.stdio.pdf', app = 's.stdio.pdf@1.7/*#editor';
function snapshot() {
  const variant = read('✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json').prototypeComponent;
  const plugins = read(base+'🔌️plugins.json');
  const playground = read(base+'🎠️playgrounds.json').find(x => x.variant === 'stdio-pdf-1-7');
  const descriptor = read('🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json');
  const factory = read('🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/📜️native-codec-factories.json');
  const authored = read('🌎️hub/🧩️compositions/🗄️stdio/📇️publication/📜️native-catalog.json');
  const trusted = read(base+'trusted-stdio-catalog.json');
  const ids = runtimeComponentClosure(plugins, [{id:variant.pluginId, appScoped:false}]);
  return {
    variant, playground:pick(playground,['variant','pluginId','cratePath','app','devContribution']),
    descriptor:{packageId:descriptor.packageId,pluginId:descriptor.manifest.pluginId,appIds:descriptor.manifest.apps.map(x=>x.id).sort()},
    closure:ids.map(id => { const p=plugins.find(x=>x.pluginId===id); if (!p) throw Error('closure owner absent: '+id); return p; }),
    factory:{...pick(factory,['schema','provider_id','plugin_id','package_id']),receipts:factory.receipts.filter(x=>x.artifact_kind===kind)},
    authored:{...pick(authored,['schemaVersion','pluginId','packageId']),nativeCodecs:authored.nativeCodecs.filter(x=>x.artifactKind===kind)},
    trusted:{...pick(trusted,['schemaVersion','pluginId','packageId']),nativeCodecs:trusted.nativeCodecs.filter(x=>x.artifactKind===kind)}
  };
}
function validate(x) {
 const errors=[];
 if (!x.variant?.apps?.includes(app)) errors.push('variant no longer advertises '+app);
 if (x.playground?.app!==app) errors.push('playground app changed or is absent');
 if (!x.descriptor.appIds.includes(app)) errors.push('descriptor no longer advertises '+app);
 if (x.playground.pluginId!==x.variant.pluginId || x.descriptor.pluginId!==x.variant.pluginId) errors.push('variant, playground and descriptor plugin owners differ');
 if (!x.closure.some(p=>p.pluginId===x.variant.pluginId)) errors.push('variant plugin missing from resolved closure');
 for (const [name,rows,field] of [['factory',x.factory.receipts,'artifact_schema'],['authored',x.authored.nativeCodecs,'artifactSchema'],['trusted',x.trusted.nativeCodecs,'artifactSchema']]) if (!rows.some(r=>r[field]==='stdio.pdf.1.7')) errors.push(name+' PDF 1.7 codec absent');
 for (const r of x.factory.receipts) for (const [name,rows] of [['authored',x.authored.nativeCodecs],['trusted',x.trusted.nativeCodecs]]) {
  const c=rows.find(c=>c.artifactSchema===r.artifact_schema);
  if (!c || c.artifactKind!==r.artifact_kind || c.factoryId!==r.factory_id || c.packSchemaHash!==r.pack_schema_hash || c.protocolSourceSha256!==r.protocol_source_sha256 || c.extension!==r.extension) errors.push(name+' codec mismatch: '+r.artifact_schema);
 }
 return errors;
}
function differences(a,b,path='$') {
 if (Object.is(a,b)) return [];
 if (a && b && typeof a==='object' && typeof b==='object' && Array.isArray(a)===Array.isArray(b)) return [...new Set([...Object.keys(a),...Object.keys(b)])].sort().flatMap(k=>differences(a[k],b[k],path+'.'+k));
 return [{path,before:a??null,after:b??null}];
}
try {
 if (process.argv[2]==='--compare') {
  if (process.argv.length!==5) throw Error('use --compare <before.json> <after.json>');
  const changes=compareOwnerSnapshots(read(process.argv[3]),read(process.argv[4]));
  if(changes.length) {console.error('PDF capture/assembly owner graph CHANGED'); for(const c of changes) console.error(JSON.stringify(c)); process.exitCode=1;}
  else console.log('PASS PDF capture/assembly owner graph unchanged');
 } else {
 const current=snapshot(), errors=validate(current);
 if (process.argv[2]==='--snapshot-v2') {
  if(errors.length) throw Error(errors.join('; '));
  const path=current.variant.manifest, manifest=Bun.TOML.parse(readFileSync(path,'utf8'));
  const composition=read('🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json');
  const owners=current.closure.map(({pluginId})=>{ const owner=composition.owners.find(x=>x.id===pluginId); if(!owner) throw Error('composition owner absent: '+pluginId); return owner; });
  const descriptor=read('🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json');
  const build={manifestPath:path, package:manifest.package, lib:manifest.lib, features:manifest.features??{}, dependencies:manifest.dependencies??{}, owners};
  const value=JSON.stringify({schema:'semio.pdf.owner-snapshot/v1',graph:current,orderedDescriptorAppIds:descriptor.manifest.apps.map(x=>x.id),build},null,2)+'\n';
  const name=process.argv[3];
  if(name) { if(process.argv.length!==4 || !/^[a-z0-9][a-z0-9-]{0,40}\.json$/.test(name)) throw Error('snapshot name must be a short generated JSON filename'); const output=resolve(dirname(fileURLToPath(import.meta.url)),'🗑️generated',name); writeFileSync(output,value,{flag:'wx'}); console.log('snapshot written: '+output); }
  else console.log(value);
 }
 else if (process.argv[2]==='--snapshot') { if(errors.length) throw Error(errors.join('; ')); console.log(JSON.stringify(current,null,2)); }
 else if(process.argv[2]==='--selftest') { const changed=structuredClone(current); changed.closure[0].dependsOn=['changed-owner']; changed.playground.app='changed-app'; if(!differences(current,changed).some(x=>x.path.includes('dependsOn')) || !validate(changed).length) throw Error('change detection failed'); console.log('PASS synthetic owner change and stable app identity rejection'); }
 else if(process.argv[2]==='--check') { const baseline=read(ticket+'pdf-owner-graph-baseline.json'), changes=differences(baseline,current); if(errors.length || changes.length) {console.error('PDF owner graph or stable identity CHANGED'); for(const e of errors) console.error('identity: '+e); for(const c of changes) console.error(JSON.stringify(c)); process.exitCode=1;} else console.log('PASS PDF owner graph and stable IDs match baseline; closure: '+current.closure.map(x=>x.pluginId).join(' → ')); }
 else throw Error('use --snapshot, --snapshot-v2, --compare, --check, or --selftest');
 }
} catch(e) { console.error('PDF metadata check failed: '+e.message); process.exitCode=2; }

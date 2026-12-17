const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const t=__dirname,source='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6-x/🦀️.rs';
const before=fs.readFileSync(source,'utf8'),anchor='/// 🧯️ The close-cleanup worker admission completes within a bounded number of host turns';
if(before.split(anchor).length!==2)throw Error('actor lifecycle test anchor changed');
const after=before.replace(anchor,fs.readFileSync(path.join(t,'reactor-marked-actor-native-law.rs'),'utf8')+'\n'+anchor);
const dir=path.join(t,'🗑️generated','marked-actor-test');fs.mkdirSync(dir,{recursive:true});const a=path.join(dir,'before'),b=path.join(dir,'after');fs.writeFileSync(a,before);fs.writeFileSync(b,after);
const result=cp.spawnSync('diff',['-u','--label','a/'+source,'--label','b/'+source,a,b],{encoding:'utf8'});if(result.status!==1)throw Error(result.stderr||'unchanged');
fs.writeFileSync(path.join(t,'reactor-marked-actor-native-test.DRAFT.patch'),result.stdout);console.log('Full native actor close law staged; managed test not yet run.');

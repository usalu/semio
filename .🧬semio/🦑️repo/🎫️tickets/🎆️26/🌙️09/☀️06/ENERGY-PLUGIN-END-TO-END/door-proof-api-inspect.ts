import {parsePatch,applyPatch} from 'diff';
const root='/Users/ueli/.l/3f08/c/159c5b290851/';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const path='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native-lifecycle/🌐️plane/🪟️compound/🦀️.rs';
let text=await Bun.file(root+path).text();
for(const name of ['door-compound-cold-draft','door-geometry-retained','door-native-validation-full-draft','door-native-preparation-full-draft','door-original-proof-draft']){
 for(const h of parsePatch(await Bun.file(dir+name+'.patch').text())){
  if(h.newFileName?.replace(/^b\//,'')!==path)continue;
  const next=applyPatch(text,h,{fuzzFactor:0});if(next===false)throw Error(name+' mismatch');text=next;
 }
}
for(const [i,l] of text.split('\n').entries())if(/pub fn (quote|advance|outcome|begin_close|result)|struct CompoundGeometryValidation|fn original_host|fn check\(/.test(l))console.log(i+1,l);

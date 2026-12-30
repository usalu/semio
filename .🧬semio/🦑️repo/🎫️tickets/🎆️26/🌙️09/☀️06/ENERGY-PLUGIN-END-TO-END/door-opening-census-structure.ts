import {parsePatch,applyPatch} from 'diff';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const h=parsePatch(await Bun.file(dir+'door-opening-census-draft.patch').text())[0]!;
const source=applyPatch('',h,{fuzzFactor:0});if(source===false)throw Error('new owner did not apply');
function requireText(v:string){if(!source.includes(v))throw Error('missing '+v)}
for(const v of ['original: Bound','source.check_binding(&self.original.0)','rank_observation_work_demand(self.row)','rank_observation_work_demand(self.scan)','custody::gated(effect, reply, quote, max','OpeningCensusResult::Orphan','OpeningCensusResult::Ambiguous','custody_impl!(original)',"fn close<'r>",'if self.closing || self.result.is_some()'])requireText(v);
if(source.indexOf('custody::gated(effect')>source.indexOf('geometry.doors.get(self.row)'))throw Error('row read outside funded turn');
if(source.includes('std_cursor!([]'))throw Error('empty generic macro expands to an unsupported impl');
console.log('Verified 12 detached census source-structure assertions; no Rust execution or type checking.');

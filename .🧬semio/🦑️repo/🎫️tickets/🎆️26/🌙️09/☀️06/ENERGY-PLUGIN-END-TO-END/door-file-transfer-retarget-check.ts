import {parsePatch,applyPatch} from 'diff';import {join} from 'node:path';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/',root='/Users/ueli/.l/3f08/c/e4eedb829d55';
const editor='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/',target=editor+'🔀️file-transfer/';
const files=new Map<string,string>();for(const h of parsePatch(await Bun.file(dir+'door-file-transfer-retarget.patch').text())){
 const path=h.newFileName!.replace(/^b\//,'');if(path.startsWith(editor+'🖼️preview/'))throw Error('obsolete preview owner');if(!path.startsWith(editor))continue;
 const prior=h.oldFileName==='/dev/null'?'':await Bun.file(join(root,path)).text();const next=applyPatch(prior,h,{fuzzFactor:0});if(next===false)throw Error('patch mismatch '+path);files.set(path,next);
}
const main=files.get(target+'🦀️.rs')!,media=files.get(editor+'🎞️media-export/🦀️.rs')!,source=files.get(target+'👁️source/🦀️.rs')!;
for(const name of ['contour','walk','frame','ring','source'])if(!main.includes('pub mod '+name+';'))throw Error('missing module '+name);
if(!media.includes('use crate::file_transfer::source::MediaSource;'))throw Error('wrong owner');
const gate=media.indexOf('media geometry proof is not installed'),push=media.indexOf('request.output_chunks.push_original');if(gate<0||push<gate)throw Error('media output precedes proof gate');
if(!source.includes('read.lease_identity() != Some(self.identity)')||!source.includes('self.owners.close_original_step(loan, body, effect)'))throw Error('source binding or close absent');
if(!media.includes('_ => InteractiveJobCloseStep::Pending { progress: step.progress() }'))throw Error('inner close prematurely completes media job');
console.log('Retarget module registration, captured media gate and retained source structure verified in memory; no Rust execution.');

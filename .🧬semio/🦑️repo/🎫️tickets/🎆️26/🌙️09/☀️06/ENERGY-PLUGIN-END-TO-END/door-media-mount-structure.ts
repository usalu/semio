import { parsePatch, applyPatch } from 'diff';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const root='/Users/ueli/.l/3f08/c/159c5b290851/';
const base='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/';
const owner=base+'🖼️preview/👁️source/🦀️.rs', media=base+'🎞️media-export/🦀️.rs';
const files=new Map<string,string>([[media,await Bun.file(root+media).text()]]);
for(const filename of ['door-media-source-draft.patch','door-media-gated-mount-draft.patch']){
 for(const h of parsePatch(await Bun.file(dir+filename).text())){
  const path=h.newFileName!.replace(/^b\//,'');
  if(path!==owner&&path!==media)continue;
  const before=files.get(path)??'';const after=applyPatch(before,h,{fuzzFactor:0});
  if(after===false)throw Error('patch mismatch: '+path);files.set(path,after);
 }
}
const m=files.get(media)!,o=files.get(owner)!;
function ok(v:boolean,msg:string){if(!v)throw Error(msg)}
function index(s:string,v:string){const i=s.indexOf(v);if(i<0)throw Error('missing '+v);return i}
const gate=index(m,'media geometry proof is not installed');
ok(index(m,'source.advance(')<gate,'source admission must precede refusal');
ok(index(m,'source.borrow(')<gate,'retained source must precede refusal');
ok(gate<index(m,'request.output_chunks.push_original'),'refusal must precede page publication');
ok(index(m,'source.invalidate(); self.closing = true')<gate,'source replacement must invalidate');
ok(index(m,'source.invalidate(); } }')>0,'close must invalidate');
const close=m.slice(index(m,"fn close_step(&mut self, cx"));
ok(index(close,'if !source.terminal_is_empty()')<index(close,'if self.buffers.is_some()'),'source must retire before buffers/request');
ok(m.includes('_ => InteractiveJobCloseStep::Pending { progress: step.progress() }'),'source completion must not complete the enclosing job');
ok(o.includes('read.lease_identity() != Some(self.identity)')&&o.includes('!self.binding.matches(cx)'),'source must bind request lease and operation');
ok(o.includes('self.owners.close_original_step(loan, body, effect)'),'original retirement loan required');
console.log('Verified 9 structural assertions against virtually patched media and source owners; no Rust execution.');

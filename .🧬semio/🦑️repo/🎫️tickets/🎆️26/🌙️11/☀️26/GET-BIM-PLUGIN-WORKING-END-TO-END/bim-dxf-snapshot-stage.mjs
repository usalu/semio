import fs from 'node:fs';import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c',sha=b=>Bun.SHA256.hash(b,'hex'),parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
for(const row of JSON.parse(fs.readFileSync(ticket+'/bim-dxf-cargo-layer-review-1654.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
function parent(p){const saved=parents.get(p);if(!saved)return fs.readFileSync(root+'/'+p,'utf8');const name=saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after;const bytes=fs.readFileSync(name);if(sha(bytes)!==saved.row.after)throw Error('bad object');return bytes.toString('utf8');}
const base='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/',rows=[];
function change(p,edit){const before=parent(p),after=edit(before),digest=sha(after),out=g+'/sheet-objects/'+digest;if(before===after)throw Error('unchanged');if(!fs.existsSync(out))fs.writeFileSync(out,after,{flag:'wx'});rows.push({stage:'guest',path:p,before:sha(before),after:digest,source:'object'});}
function replace(s,a,b){if(s.split(a).length!==2)throw Error('anchor mismatch '+a.slice(0,100));return s.replace(a,b)}
change(base+'🚪️io/📤️export/🖇️underlays/🦀️.rs',s=>replace(s,'/// 📦️ The bytes of the chunk',fs.readFileSync(ticket+'/bim-dxf-snapshot-placed.rs','utf8')+fs.readFileSync(ticket+'/bim-dxf-visible-at.rs','utf8')+'\n/// 📦️ The bytes of the chunk'));
change(base+'🚪️io/📤️export/📄️sheets/🖇️vectors/🦀️.rs',s=>{
 s=replace(s,'/// 🧵️ A sheet projection whose source chunks are decoded incrementally.',fs.readFileSync(ticket+'/bim-dxf-snapshot-state.rs','utf8')+'\n/// 🧵️ A sheet projection whose source chunks are decoded incrementally.');
 s=replace(s,'                    self.reference += 1;\n                    self.chunk = 0;','                    self.reference += 1;\n                    self.chunk = 0;\n                    if let Some(visible) = self.visible.as_mut() { visible.current = None; }');
 s=replace(s,'    reference: usize,','    reference: usize,\n    visible: Option<VisibleUnderlays>,\n    layers: Option<ReferenceLayers>,');
 const a=`            let shown = viewport.drawn_view().map_or_else(Vec::new, |view| underlays::shown_in(model, view));
            if let Some(reference) = shown.get(self.reference) {
                if self.advance_reference(model, viewport, reference)? {
                    self.retiring = true;
                }
            } else {
                self.viewport += 1;
                self.reference = 0;
            }
`;
 s=replace(s,a,fs.readFileSync(ticket+'/bim-dxf-snapshot-step.rs','utf8'));
 const start=s.indexOf('        let Some(mut entry) = self.blocks.last_entry() else { return true };'),end=s.indexOf('\n    }\n\n    fn advance_reference',start);
 if(start<0||end<0)throw Error('retire anchor');s=s.slice(0,start)+fs.readFileSync(ticket+'/bim-dxf-snapshot-retire.rs','utf8')+s.slice(end);
 s=replace(s,'let UnderlayContent::Drawing { step, styles, chunks, .. } = reference.content','let UnderlayContent::Drawing { step, styles, chunks, layers: drawing_layers, .. } = reference.content');
 s=replace(s,'        let (of_layers, hidden) = (underlays::layer_styles(reference), underlays::hidden_layers(reference));',fs.readFileSync(ticket+'/bim-dxf-snapshot-layers.rs','utf8').trimEnd());
 s=replace(s,'replay.step(&mut self.blocks, &of_layers, &hidden, &mut emit)','replay.step(&mut self.blocks, of_layers, hidden, &mut emit)');
 s=replace(s,'/// ▶️ Reads at most the requested number of reference chunks or viewport transitions.','/// ▶️ Advances the projection by at most the requested work units. The model and sheet stay fixed until completion.');
 const testEnd=s.lastIndexOf("\n}");if(testEnd<0)throw Error("test module");s=s.slice(0,testEnd)+fs.readFileSync(ticket+"/bim-dxf-snapshot-test.rs","utf8")+s.slice(testEnd);
 return s;
});
function create(p,source){try{parent(p);throw Error('already exists '+p)}catch(e){if(e.code!=='ENOENT')throw e}const after=fs.readFileSync(ticket+'/'+source),digest=sha(after),out=g+'/sheet-objects/'+digest;if(!fs.existsSync(out))fs.writeFileSync(out,after,{flag:'wx'});rows.push({stage:'guest',path:p,before:null,after:digest,source:'object'});}
create(base+'🚪️io/📤️export/📄️sheets/🖇️vectors/🧫️discovery.json','bim-dxf-discovery-vectors.json');
create(base+'🚪️io/📤️export/📄️sheets/🖇️vectors/🧫️discovery.schema.json','bim-dxf-discovery-vectors.schema.json');
const fragment=JSON.stringify(rows,null,2)+'\n';fs.writeFileSync(ticket+'/bim-dxf-snapshot-draft.json',fragment);console.log(JSON.stringify({fragment:sha(fragment),rows},null,2));

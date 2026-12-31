import fs from 'node:fs';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c',sha=b=>Bun.SHA256.hash(b,'hex');
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
for(const row of JSON.parse(fs.readFileSync(ticket+'/bim-dxf-cargo-layer-review-1629.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
function parent(p){const saved=parents.get(p);if(!saved)return fs.readFileSync(root+'/'+p,'utf8');const name=saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after;const bytes=fs.readFileSync(name);if(sha(bytes)!==saved.row.after)throw Error('bad object');return bytes.toString('utf8');}
const base='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/',kit=base+'🧬️schema/🖇️underlay-kit/',rows=[];
function change(p,edit){let before;try{before=parent(p)}catch(e){if(e.code!=='ENOENT')throw e;before=null}const after=edit(before),digest=sha(after),out=g+'/sheet-objects/'+digest;if(before===after)throw Error('unchanged');if(!fs.existsSync(out))fs.writeFileSync(out,after,{flag:'wx'});rows.push({stage:'guest',path:p,before:before===null?null:sha(before),after:digest,source:'object'});}
function replace(s,a,b){if(s.split(a).length!==2)throw Error('anchor mismatch '+a.slice(0,100));return s.replace(a,b)}
change(kit+'〰️paths/🦀️.rs',s=>replace(s,'#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Insert','#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]\npub struct Insert'));
change(base+'🚪️io/📤️export/🖇️underlays/🦀️.rs',s=>{
 s=replace(s,'pub type Blocks = BTreeMap<u32, Vec<(Option<u32>, u32, bool, bool, Vec<[f64; 2]>)>>;','pub type Blocks = BTreeMap<u32, Vec<BlockPath>>;'+fs.readFileSync(ticket+'/bim-dxf-block-retire.rs','utf8'));
 s=replace(s,'paths.into_iter().map(|path| (layer, style, path.closed, false, path.points))','paths.into_iter().map(|path| BlockPath(layer, style, path.closed, false, path.points))');
 s=replace(s,'shapes.push((layer, style, false, true, line.to_vec()))','shapes.push(BlockPath(layer, style, false, true, line.to_vec()))');
 s=replace(s,'for (own, raw, closed, text, points) in blocks.get(&insert.block).into_iter().flatten()','for BlockPath(own, raw, closed, text, points) in blocks.get(&insert.block).into_iter().flatten()');
 s=replace(s,'        low[0] <= self.high[0] && high[0] >= self.low[0] && low[1] <= self.high[1] && high[1] >= self.low[1]\n    }\n}', '        self.meets_bounds(low, high)\n    }\n\n    /// 🔲️ Whether a file-space box intersects the visible reach.\n    pub fn meets_bounds(&self, low: [f64; 2], high: [f64; 2]) -> bool {\n        low[0] <= self.high[0] && high[0] >= self.low[0] && low[1] <= self.high[1] && high[1] >= self.low[1]\n    }\n}');
 return replace(s,'/// 📏️ Paper millimetres per file unit of an underlay.',fs.readFileSync(ticket+'/bim-dxf-mixed-replay.rs','utf8')+'\n/// 📏️ Paper millimetres per file unit of an underlay.');
});
change(base+'🚪️io/📤️export/📄️sheets/🖇️vectors/🦀️.rs',s=>{
 s=replace(s,'for (remaining, done) in cases["remaining"].as_array().expect("remaining").iter().zip(cases["done"].as_array().expect("done")) {','for (i, (remaining, done)) in cases["remaining"].as_array().expect("remaining").iter().zip(cases["done"].as_array().expect("done")).enumerate() {');
 s=replace(s,'            assert_eq!(retiring.blocks.values().map(Vec::len).sum::<usize>(), remaining.as_u64().expect("count") as usize);','            assert_eq!(retiring.blocks.values().map(Vec::len).sum::<usize>(), remaining.as_u64().expect("count") as usize);\n            assert_eq!(retiring.blocks.values().flatten().map(|path| path.4.len()).sum::<usize>(), cases["pointsRemaining"][i].as_u64().expect("points") as usize);');
 s=replace(s,'#[derive(semio_framework_value::RetireOwned)]\npub struct VectorStroke','pub struct VectorStroke');
 s=replace(s,'/// 🧵️ A sheet projection whose source chunks are decoded incrementally.',fs.readFileSync(ticket+'/bim-dxf-vector-retire.rs','utf8')+'\n/// 🧵️ A sheet projection whose source chunks are decoded incrementally.');
 s=replace(s,'        let map = |x, y| viewport.map.point(&viewport.window, x, y);','        if self.pending_stroke.as_ref().is_some_and(|stroke| stroke.discarding) {\n            if self.pending_stroke.as_mut().unwrap().points.0.pop().is_none() { self.pending_stroke = None; }\n            return Ok(false);\n        }\n        let map = |x, y| viewport.map.point(&viewport.window, x, y);');
 s=replace(s,'        if entry.get_mut().pop().is_none() { entry.remove(); }','        if let Some(path) = entry.get_mut().last_mut() {\n            if path.4.pop().is_none() { entry.get_mut().pop(); }\n        } else { entry.remove(); }');
 s=replace(s,'(None, 0, false, false, vec![[1.0, 2.0]])','underlays::BlockPath(None, 0, false, false, vec![[1.0, 2.0]])');
 s=replace(s,'    text: Option<underlays::TextReplay>,','    replay: Option<underlays::ChunkReplay>,\n    pending_stroke: Option<PendingStroke>,');
 s=replace(s,'/// 🧵️ A sheet projection whose source chunks are decoded incrementally.',fs.readFileSync(ticket+'/bim-dxf-sheet-pending.rs','utf8')+'\n/// 🧵️ A sheet projection whose source chunks are decoded incrementally.');
 const a=s.indexOf('        let strokes = self.strokes.entry(viewport.viewport.clone()).or_default();'),b=s.indexOf('\n    }\n}',a);
 if(a<0||b<0)throw Error('vector anchor');
 const part=fs.readFileSync(ticket+'/bim-dxf-sheet-events.rs','utf8')+`        if let Some(replay) = self.replay.as_mut() {
            if replay.step(&mut self.blocks, &of_layers, &hidden, &mut emit).map_err(|error| format!("the underlay chunk '{key}' does not decode: {error}"))? {
                self.replay = None;
                self.chunk += 1;
            }
            return Ok(self.chunk == chunks.len());
        }
        let sections = semio_s_artifact_bim_model_underlay_kit::paths::decode_chunk(underlays::chunk(model, key)?, *step)
            .map_err(|error| format!("the underlay chunk '{key}' does not decode: {error}"))?;
        self.replay = Some(underlays::ChunkReplay::new(sections));
        Ok(false)`;
 return s.slice(0,a)+part+s.slice(b);
});
change(base+'🚪️io/📤️export/🖇️underlays/🧪️tests/🔬️unit/🦀️.rs',s=>s+fs.readFileSync(ticket+'/bim-dxf-mixed-test.rs','utf8'));
change(base+'🚪️io/📤️export/📄️sheets/🖇️vectors/🧫️retire.json',s=>fs.readFileSync(ticket+'/bim-dxf-mixed-retire.json','utf8'));
change(base+'🚪️io/📤️export/📄️sheets/🖇️vectors/🧫️retire.schema.json',s=>{const x=JSON.parse(s);x.required.push('pointsRemaining');x.properties.pointsRemaining=x.properties.remaining;return JSON.stringify(x,null,2)+'\n'});
const fragment=JSON.stringify(rows,null,2)+'\n';fs.writeFileSync(ticket+'/bim-dxf-mixed-mount-draft.json',fragment);console.log(JSON.stringify({fragment:sha(fragment),rows},null,2));

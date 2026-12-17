"""📦 Stage bounded lookup of scene layer and asset identities."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-scene-identity-dec13"
packed = generated / "wgpu-mounted-draw-export-and-svg-denial-dec13.zip"
parent_hash = "21a930d9d4d330839c968d9504e59261a1bec5e172bb47a45b36b37504ee2602"
source_hash = "d9542b629eae778adf2058e58bc43461d019d26c9d74aaaec6e9f02955c54cb9"

def digest(value):
    return sha256(value).hexdigest()

def one(text, previous, updated):
    assert text.count(previous) == 1, previous
    return text.replace(previous, updated, 1)

assert digest(packed.read_bytes()) == parent_hash
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = (name for name in manifest["outputs"] if name.endswith("🎬️scene/📋️prepare/🦀️.rs"))
    previous = source.read("tree/" + path)
    assert digest(previous) == manifest["outputs"][path] == source_hash
    old = previous.decode()
    cursor_anchor = "/// 🧱️ Inline bounded traversal retains only the output payloads admitted by the original work ledger."
    updated = one(old, cursor_anchor, (ticket / "draw-scene-identity-index-dec13.rs").read_text() + cursor_anchor)
    cursor_state = " validate_at:usize,ref_at:usize,cycle_at:usize,"
    updated = one(updated, cursor_state, """
 node_index: SceneIdentityIndex,
 asset_index: SceneIdentityIndex,
 duplicate_at: usize,
 duplicate_comparison: SceneIdentityComparison,
 lookup: SceneIdentitySearch,
""" + cursor_state)
    state_init = "validate_at:0,ref_at:0,cycle_at:0,"
    updated = one(updated, state_init, """node_index:SceneIdentityIndex::new(),asset_index:SceneIdentityIndex::new(),duplicate_at:1,duplicate_comparison:SceneIdentityComparison::default(),lookup:SceneIdentitySearch::default(),""" + state_init)
    updated = one(updated, "self.layers>=self.limits.max_nodes||self.plan.nodes.iter().any(|node|b.id.eq_str(&node.id))", "self.layers>=self.limits.max_nodes")
    updated = one(updated, 'if self.frame_count==0{if work.can_step(){self.transition("validation");}return Ok(true);}', 'if self.frame_count==0{if work.can_step(){self.transition("sceneIndex");}return Ok(true);}')
    begin = updated.index('    "validation"=>{') if '    "validation"=>{' in updated else updated.index('   "validation"=>{')
    end = updated.index('\n    _=>{}', begin) if '\n    _=>{}' in updated[begin:] else updated.index('\n   _=>{}', begin)
    assert updated[begin:end].count("self.plan.nodes.iter()") == 2
    updated = updated[:begin] + """   "sceneIndex" => {
    if !work.can_step() { return Ok(false); }
    let nodes = &self.plan.nodes;
    let assets = &self.plan.assets;
    if !self.node_index.sorted(nodes.len()) {
     self.node_index.advance(nodes.len(), |position| nodes[position].id.as_str());
    } else if !self.asset_index.sorted(assets.len()) {
     self.asset_index.advance(assets.len(), |position| assets[position].id.as_str());
    } else if self.duplicate_at < nodes.len() {
     let left = self.node_index.position(self.duplicate_at - 1);
     let right = self.node_index.position(self.duplicate_at);
     if let Some(order) = self.duplicate_comparison.advance(&nodes[left].id, &nodes[right].id) {
      if order == std::cmp::Ordering::Equal {
       return Err(preparation_invalid("Duplicate scene identity or layer limit"));
      }
      self.duplicate_at += 1;
     }
    } else {
     self.transition("validation");
    }
   },
   "validation" => {
    if !work.can_step() { return Ok(false); }
    let nodes = &self.plan.nodes;
    let Some(node) = nodes.get(self.validate_at) else {
     self.transition("cycles");
     return Ok(true);
    };
    let assets = &self.plan.assets;
    let asset = match &node.content {
     DocumentSceneContent::Image { asset, .. } => Some(asset),
     DocumentSceneContent::Trace { source, .. } => Some(source),
     _ => None,
    };
    if let Some(key) = asset {
     match self.lookup.advance(&self.asset_index, assets.len(), key, |position| assets[position].id.as_str()) {
      SceneIdentityMatch::Pending => return Ok(true),
      SceneIdentityMatch::Missing => return Err(preparation_invalid("Missing scene source asset")),
      SceneIdentityMatch::Found(_) => {}
     }
    }
    if let Some(key) = node.content.children().get(self.ref_at) {
     match self.lookup.advance(&self.node_index, nodes.len(), key, |position| nodes[position].id.as_str()) {
      SceneIdentityMatch::Pending => return Ok(true),
      SceneIdentityMatch::Missing => return Err(preparation_invalid("Missing scene operand")),
      SceneIdentityMatch::Found(_) => self.ref_at += 1,
     }
    } else {
     self.validate_at += 1;
     self.ref_at = 0;
    }
   },
   "cycles" => {
    if !work.can_step() { return Ok(false); }
    let nodes = &self.plan.nodes;
    if self.graph_len > 0 {
     let (index, at) = self.graph[self.graph_len - 1];
     if let Some(key) = nodes[index].content.children().get(at) {
      let next = match self.lookup.advance(&self.node_index, nodes.len(), key, |position| nodes[position].id.as_str()) {
       SceneIdentityMatch::Pending => return Ok(true),
       SceneIdentityMatch::Missing => return Err(preparation_invalid("Missing scene operand")),
       SceneIdentityMatch::Found(next) => next,
      };
      if self.visiting[next] { return Err(preparation_invalid("Cyclic scene operands")); }
      self.graph[self.graph_len - 1].1 += 1;
      if !self.visited[next] {
       self.visiting[next] = true;
       self.graph[self.graph_len] = (next, 0);
       self.graph_len += 1;
      }
     } else {
      self.graph_len -= 1;
      self.visiting[index] = false;
      self.visited[index] = true;
     }
    } else if self.cycle_at < nodes.len() {
     let index = self.cycle_at;
     self.cycle_at += 1;
     if !self.visited[index] {
      self.visiting[index] = true;
      self.graph[0] = (index, 0);
      self.graph_len = 1;
     }
    } else {
     self.transition("complete");
     self.step_work = 1;
     return Ok(false);
    }
   },""" + updated[end:]
    assert 'sceneIndex' in updated and updated != old
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_hash}}
    final["outputs"] = {**manifest["outputs"], path: digest(updated.encode())}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = updated.encode() if part == path else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "draw-scene-identity-index-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(old.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path))
print(digest(result.read_bytes()), final["outputs"][path])

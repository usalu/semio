"""🧾 Compose disjoint routed-retirement and input-seal stages with the coordinator lock update."""
from hashlib import sha256
import json
from pathlib import Path
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-routed-retirement-and-input-seal-current-dec13"
selector = (
    ("wgpu-mounted-canvas-managed-grant-liveness-dec13", "6ec915465276fd3a16d304d2dce2f22ab0268ee104086f055db5dc42225ce9ce"),
    ("wgpu-mounted-canvas-routed-frame-retirement-dec13", "3b24dae8947c0b14b8405ff575a8fc245e1a2cb0a04d1d9496dcde95edafbed4"),
    ("wgpu-mounted-canvas-input-fingerprint-digests-dec13", "347d984a697d55a0eb0c6ad3cd23ed256afc5813f787eda45065d8fdb3459815"),
)

def sha(data):
    return sha256(data).hexdigest()

def verified(item):
    file = generated / (item[0] + ".zip")
    assert sha(file.read_bytes()) == item[1]
    return ZipFile(file)

def records(data):
    text = data.decode()
    parts = text.split("\n[[package]]\n")
    result = {}
    for part in parts[1:]:
        package = tomllib.loads("[[package]]\n" + part)["package"][0]
        key = (package["name"],package["version"],package.get("source"))
        assert key not in result,key
        result[key] = "\n[[package]]\n" + part
    return parts[0],result

with verified(selector[0]) as common, verified(selector[1]) as retirement, verified(selector[2]) as seal:
    manifest = json.loads(common.read("stage.json"))
    names = set(common.namelist())
    outputs = {}
    for draft in (retirement,seal):
        leaf = json.loads(draft.read("stage.json"))
        assert leaf["bases"] == manifest["bases"]
        assert set(draft.namelist()) == names
        assert leaf["outputs"].keys() == manifest["outputs"].keys()
        for path, digest in leaf["outputs"].items():
            body = draft.read("tree/" + path)
            assert sha(body) == digest,path
            if digest == manifest["outputs"][path]:
                continue
            assert path not in outputs,path
            outputs[path] = body
    assert len(outputs) == 6, outputs.keys()

    def replace_in(code, old, new):
        assert code.count(old) == 1, (old,code.count(old))
        return code.replace(old,new,1)

    window, = (path for path in outputs if path.endswith("📍️window-and-tooltips/🦀️.rs"))
    code = outputs[window].decode()
    code = replace_in(code, """pub struct UiCandidateFingerprint {
    values: [u64; 10],
    tree: Option<u64>,
}""","""struct UiCandidateFingerprint {
    candidate_base_interaction_epoch: u64,
    document_revision: u64,
    theme_revision: u64,
    viewport_revision: u64,
    viewport: [u32; 2],
    layout_generation: u64,
    surface_generation: u64,
    layout_epoch: u64,
    tree_incarnation: Option<u64>,
    candidate_ready: bool,
    scene_resource_visibility_hold: bool,
    candidate_reconciled: bool,
    candidate_retirements_resolved: bool,
    candidate_resource_marker: bool,
    candidate_scene_resource_lane: bool,
}

/// 🪪 Captures one presentation witness and its exact sealed candidate.
#[derive(Clone, Copy)]
pub struct UiSealedInputCandidate {
    pub witness: u64,
    fingerprint: UiCandidateFingerprint,
}""")
    code = replace_in(code, """    pub sealed_input_candidate: Option<(u64, u64)>,
    pub sealed_input_fingerprint: Option<UiCandidateFingerprint>,""", """    pub sealed_input_candidate: Option<UiSealedInputCandidate>,""")
    code = replace_in(code, "            sealed_input_fingerprint: None,\n","")
    first = code.index("    pub fn input_candidate_fingerprint(")
    next_doc = code.index("    /// 🚨️", first)
    code = code[:first] + """    fn input_candidate_fingerprint(&self) -> UiCandidateFingerprint {
        UiCandidateFingerprint {
            candidate_base_interaction_epoch: self.candidate_base_interaction_epoch,
            document_revision: self.revision,
            theme_revision: self.theme_revision,
            viewport_revision: self.viewport_revision,
            viewport: [self.viewport.0.to_bits(), self.viewport.1.to_bits()],
            layout_generation: self.layout_generation,
            surface_generation: self.accessibility_generation,
            layout_epoch: self.tree.layout_publication_epoch(),
            tree_incarnation: self.tree.incarnation(),
            candidate_ready: self.candidate_ready,
            scene_resource_visibility_hold: self.scene_resource_visibility_hold,
            candidate_reconciled: self.candidate_reconciled,
            candidate_retirements_resolved: self.candidate_retirements_resolved,
            candidate_resource_marker: self.candidate_resource_marker,
            candidate_scene_resource_lane: self.candidate_scene_resource_lane,
        }
    }

    /// 🪪 Seals the current candidate after interaction transfer.
    pub fn seal_input_candidate(&mut self, witness: u64) {
        self.sealed_input_candidate = Some(UiSealedInputCandidate {
            witness,
            fingerprint: self.input_candidate_fingerprint(),
        });
    }

    pub fn input_candidate_matches(&self, witness: u64) -> bool {
        self.closing.is_none() && self.candidate_ready && !self.scene_resource_visibility_hold
            && self.sealed_input_candidate.is_some_and(|sealed| sealed.witness == witness
                && sealed.fingerprint.candidate_base_interaction_epoch == self.presented_interaction_epoch
                && sealed.fingerprint == self.input_candidate_fingerprint())
    }

""" + code[next_doc:]
    outputs[window] = code.encode()

    ui, = (path for path in outputs if path.endswith("🏁️ui-state-and-presented-input/🦀️.rs"))
    code = outputs[ui].decode()
    code = replace_in(code, """            window.sealed_input_candidate = Some((witness, window.candidate_base_interaction_epoch));
            window.sealed_input_fingerprint = Some(window.input_candidate_fingerprint());""", """            window.seal_input_candidate(witness);""")
    assert code.count("is_some_and(|(candidate, _)| candidate == witness)") == 2
    code = code.replace("is_some_and(|(candidate, _)| candidate == witness)", "is_some_and(|sealed| sealed.witness == witness)")
    assert code.count("            window.sealed_input_fingerprint = None;\n") == 2
    code = code.replace("            window.sealed_input_fingerprint = None;\n","")
    outputs[ui] = code.encode()

    with ZipFile(generated / (selector[0][0] + "-final-peer.zip")) as old_peer, ZipFile(generated / (selector[1][0] + "-ports-dependencies-peer.zip")) as new_peer:
        comparison = json.loads(new_peer.read("manifest.json"))
        path, = comparison["guardFailures"]
        assert path == "Cargo.lock" and path not in outputs
        prior, current = comparison["guardFailures"][path]
        assert prior == manifest["bases"][path]
        old_bytes, staged_bytes, new_bytes = old_peer.read("peer/" + prior),common.read("tree/" + path),new_peer.read("peer/" + current)
        assert [sha(value) for value in (old_bytes,staged_bytes,new_bytes)] == [prior,manifest["outputs"][path],current]
        old_head, old = records(old_bytes)
        staged_head, staged = records(staged_bytes)
        new_head, new = records(new_bytes)
        assert old_head == staged_head == new_head
        assert staged.keys() == old.keys()
        changed = {key for key, record in staged.items() if old[key] != record}
        assert len(changed) == 3
        assert all(new.get(key) == old[key] for key in changed),changed
        merged = {key: staged[key] if key in changed else record for key,record in new.items()}
        outputs[path] = (new_head + "".join(merged.values())).encode()
        assert records(outputs[path])[1] == merged
        bases = {**manifest["bases"],path:current}

    final = {**manifest,"id":name,"bases":bases,"coordinator_lock_event":comparison["effective"]["Cargo.lock"]["hlc"]}
    final["parents"] = [{"name":item[0]+".zip","sha256":item[1]} for item in selector[1:]]
    final["outputs"] = {**manifest["outputs"],**{path:sha(body) for path,body in outputs.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result,"x") as archive:
        for record in common.namelist():
            if record == "stage.json":
                value = json.dumps(final,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in outputs:
                value = outputs[record.removeprefix("tree/")]
            else:
                value = common.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(outputs))

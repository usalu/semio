"""📇 Index pending Canvas raster requests without another backing allocation."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-request-lookup-r2-dec13"
packed = generated / "wgpu-mounted-canvas-raster-owner-keys-dec13.zip"
parent_sha = "336914ccf6648359d3d5be2736198ce7d51ede444c9c8f495d5a7f7ff5a2e894"
assert sha256(packed.read_bytes()).hexdigest() == parent_sha

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = (p for p in manifest["outputs"] if p.endswith("🪣️packet-image-and-blend/🦀️.rs"))
    data = source.read("tree/" + path)
    assert sha256(data).hexdigest() == manifest["outputs"][path]
    code = data.decode()

    doc = "/// 🧺 Owns bounded raster requests until the containing frame is committed."
    code = once(code, doc, "const CANVAS_RASTER_LOOKUP_BUCKETS: usize = 128;\n\n"+doc)
    code = once(code, "    requests: std::collections::VecDeque<CanvasRasterRequest>,",
        """    requests: std::collections::VecDeque<CanvasRasterRequest>,
    lookup: Option<[u16; CANVAS_RASTER_LOOKUP_BUCKETS]>,""")
    code = once(code, "    asset_source: Option<usize>,\n}", "    asset_source: Option<usize>,\n    next_in_bucket: u16,\n}")
    code = once(code, "        Self { requests: std::collections::VecDeque::new(), source_bytes: 0, max_requests, max_source_bytes }",
        "        Self { lookup: Some([0; CANVAS_RASTER_LOOKUP_BUCKETS]), max_requests, max_source_bytes, ..Self::default() }")

    anchor = "    fn available(&self, surface: &str, item: &str, source: &str)"
    code = once(code, anchor, """    /// 🔍 Resolves the full owner tuple after selecting its collection bucket.
    fn find_request(&self, surface: &str, item: &str, asset: bool) -> Option<usize> {
        if surface.len().saturating_add(item.len()).saturating_add(32) > RASTER_UPLOAD_KEY_BYTE_CAPACITY {
            return None;
        }
        let matches = |request: &CanvasRasterRequest| {
            request.asset_source.is_some() == asset && request.surface_id == surface && request.layer_id == item
        };
        let Some(lookup) = &self.lookup else { return self.requests.iter().position(matches) };
        let mut next = lookup[canvas_raster_bucket(surface, item, asset)];
        while let Some(index) = next.checked_sub(1).map(usize::from) {
            let request = &self.requests[index];
            if matches(request) {
                return Some(index);
            }
            next = request.next_in_bucket;
        }
        None
    }

""" + anchor)
    anchor = "impl CanvasRasterRequests {"
    code = once(code, anchor, """/// 🧺 Keeps bucket selection independent of the retained source bytes.
fn canvas_raster_bucket(surface: &str, item: &str, asset: bool) -> usize {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (surface, item, asset).hash(&mut hasher);
    hasher.finish() as usize % CANVAS_RASTER_LOOKUP_BUCKETS
}

""" + anchor)

    code = once(code, "        let request = CanvasRasterRequest {\n            surface_id:",
        "        let mut request = CanvasRasterRequest {\n            surface_id:")
    code = once(code, """            asset_source,
        };
        self.requests.try_reserve(1).map_err(|_| CanvasRasterRequestError::Capacity)?;
        self.requests.push_back(request);""",
        """            asset_source,
            next_in_bucket: 0,
        };
        self.requests.try_reserve(1).map_err(|_| CanvasRasterRequestError::Capacity)?;
        if let Some(lookup) = &mut self.lookup {
            if let Ok(position) = u16::try_from(self.requests.len() + 1) {
                let bucket = canvas_raster_bucket(surface, item, asset_source.is_some());
                request.next_in_bucket = std::mem::replace(&mut lookup[bucket], position);
            } else {
                self.lookup = None;
            }
        }
        self.requests.push_back(request);""")
    code = once(code, """        let key = canvas_raster_key("canvas-image:", surface_id, layer_id)
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
        if self.requests.iter().any(|request| request.key == key) {
            return Err(CanvasRasterRequestError::DuplicateKey);
        }
""", """        if self.find_request(surface_id, layer_id, false).is_some() {
            return Err(CanvasRasterRequestError::DuplicateKey);
        }
        let key = canvas_raster_key("canvas-image:", surface_id, layer_id)
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
""")
    code = once(code, """        if let Some(index) = self.requests.iter().position(|request| request.asset_source.is_some()
            && request.surface_id == surface && request.layer_id == asset)
        {""", """        if let Some(index) = self.find_request(surface, asset, true) {""")
    code = once(code, "    pub fn restore_next_owned(&mut self, request: CanvasRasterRequest) {",
        "    pub fn restore_next_owned(&mut self, request: CanvasRasterRequest) {\n        self.lookup = None;")
    code = once(code, "    pub fn take_next_owned(&mut self) -> Option<CanvasRasterRequest> {\n        let request = self.requests.pop_front()?;",
        """    /// 📤 Transfers the FIFO head and ends index use for this collector.
    pub fn take_next_owned(&mut self) -> Option<CanvasRasterRequest> {
        let request = self.requests.pop_front()?;
        self.lookup = None;""")
    code = once(code, '''                let request = self.requests.pop_front().expect("front request remains owned");
                self.source_bytes -= request.surface_id.len() + request.layer_id.len() + request.source.len();''',
        '''                let request = self.take_next_owned().expect("front request remains owned");''')

    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_sha},
             "outputs": {**manifest["outputs"], path: sha256(code.encode()).hexdigest()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, digest in sorted(final["outputs"].items()):
            value = code.encode() if part == path else source.read("tree/" + part)
            assert sha256(value).hexdigest() == digest
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(name, sha256(result.read_bytes()).hexdigest())

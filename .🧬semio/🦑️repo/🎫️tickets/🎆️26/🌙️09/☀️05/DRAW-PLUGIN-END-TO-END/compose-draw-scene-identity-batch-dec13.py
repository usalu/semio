"""📦 Bound scene-index work per scheduler step while batching short comparisons."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-scene-identity-batched-dec13"
packed = generated / "wgpu-mounted-draw-scene-identity-dec13.zip"
parent_hash = "8856cb3fb8f632e8b55edd8c4b40979ef3b1453a381a9b7b5e8f44787b93c1fc"
assert sha256(packed.read_bytes()).hexdigest() == parent_hash

def one(text, previous, updated):
    assert text.count(previous) == 1, previous
    return text.replace(previous, updated, 1)

helper = (ticket / "draw-scene-identity-index-dec13.rs").read_text()
updated = one(helper, "const SCENE_ID_COMPARE_BYTES: usize = 64;", "const SCENE_ID_COMPARE_BYTES: usize = 64;\nconst SCENE_ID_INDEX_UNITS: usize = 16;")
updated = one(updated, """    fn advance<'a>(&mut self, len: usize, key: impl Fn(usize) -> &'a str) {
        use std::cmp::Ordering;""", """    fn advance<'a>(&mut self, len: usize, key: impl Fn(usize) -> &'a str) {
        for _ in 0..SCENE_ID_INDEX_UNITS {
            if self.sorted(len) || !self.merge_step(len, &key) {
                break;
            }
        }
    }

    fn merge_step<'a>(&mut self, len: usize, key: &impl Fn(usize) -> &'a str) -> bool {
        use std::cmp::Ordering;""")
updated = one(updated, """            let Some(order) = self.comparison.advance(key(self.position(self.left)), key(self.position(self.right))) else {
                return;
            };""", """            let Some(order) = self.comparison.advance(key(self.position(self.left)), key(self.position(self.right))) else {
                return false;
            };""")
updated = one(updated, """        } else {
            return;
        }
        self.left = self.run;
        self.right = (self.run + self.width).min(len);
    }""", """        } else {
            return true;
        }
        self.left = self.run;
        self.right = (self.run + self.width).min(len);
        true
    }""")
updated = one(updated, """        let upper = *self.upper.get_or_insert(len);
        if self.lower == upper {
            *self = Self::default();
            return SceneIdentityMatch::Missing;
        }
        let middle = self.lower + (upper - self.lower) / 2;
        let position = index.position(middle);
        match self.comparison.advance(needle, key(position)) {
            Some(Ordering::Equal) => {
                *self = Self::default();
                return SceneIdentityMatch::Found(position);
            }
            Some(Ordering::Less) => self.upper = Some(middle),
            Some(Ordering::Greater) => self.lower = middle + 1,
            None => {}
        }
        SceneIdentityMatch::Pending""", """        for _ in 0..SCENE_ID_INDEX_UNITS {
            let upper = *self.upper.get_or_insert(len);
            if self.lower == upper {
                *self = Self::default();
                return SceneIdentityMatch::Missing;
            }
            let middle = self.lower + (upper - self.lower) / 2;
            let position = index.position(middle);
            match self.comparison.advance(needle, key(position)) {
                Some(Ordering::Equal) => {
                    *self = Self::default();
                    return SceneIdentityMatch::Found(position);
                }
                Some(Ordering::Less) => self.upper = Some(middle),
                Some(Ordering::Greater) => self.lower = middle + 1,
                None => break,
            }
        }
        SceneIdentityMatch::Pending""")

with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = (name for name in manifest["outputs"] if name.endswith("🎬️scene/📋️prepare/🦀️.rs"))
    previous = source.read("tree/" + path)
    assert sha256(previous).hexdigest() == manifest["outputs"][path]
    original = previous.decode()
    new = one(original, helper, updated)
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_hash}}
    final["outputs"] = {**manifest["outputs"], path: sha256(new.encode()).hexdigest()}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = new.encode() if part == path else source.read("tree/" + part)
            assert sha256(value).hexdigest() == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "draw-scene-identity-batching-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(original.splitlines(keepends=True), new.splitlines(keepends=True), "a/" + path, "b/" + path))
print(sha256(result.read_bytes()).hexdigest(), final["outputs"][path])

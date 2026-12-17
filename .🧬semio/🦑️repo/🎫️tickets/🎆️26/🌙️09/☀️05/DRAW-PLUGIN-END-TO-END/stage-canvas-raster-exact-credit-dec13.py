"""📏 Stage exact Canvas raster credit before output allocation."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-exact-credit-dec13"
packed = generated / "wgpu-mounted-canvas-raster-request-lookup-r2-dec13.zip"
parent_sha = "ad355993467dcb77e71be699d7563405e3c56484d2efdabbff5455611cdcd1a0"
assert sha256(packed.read_bytes()).hexdigest() == parent_sha

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    edits = {}

    def read(suffix):
        path, = (p for p in manifest["outputs"] if p.endswith(suffix))
        data = source.read("tree/" + path)
        assert sha256(data).hexdigest() == manifest["outputs"][path]
        return path, data.decode()

    path, code = read("📷️png/📥️decode/🦀️.rs")
    before = " pub fn progress(&self)->PngDecodeProgress"
    edits[path] = once(code, before, """ /// 📏 Reports dimensions after the original IHDR bytes pass PNG validation.
 pub fn validated_extent(&self) -> Option<(u32, u32)> {
  let header = self.header.as_ref()?;
  Some((header.width, header.height))
 }
""" + before)

    path, code = read("🖼️image/📥️decode/🦀️.rs")
    before = " pub fn progress(&self)->ImageDecodeProgress"
    edits[path] = once(code, before, """ /// 📐 Reports the validated raster extent before materialization.
 pub fn decoded_extent(&self) -> Option<(u32, u32)> {
  self.png()?.validated_extent()
 }
""" + before)

    path, code = read("🪣️packet-image-and-blend/🦀️.rs")
    code = code.replace("initial_claimed", "extent_claimed")
    code = once(code, """        if !self.extent_claimed {
            let grant = effect.grant();""", """        if let Some((width, height)) = self.pending_extent_claim() {
            let grant = effect.grant();""")
    code = once(code, "            return match reservation.try_claim_step(512, 512)", "            return match reservation.try_claim_step(width, height)")
    code = code.replace("raster initial claim", "raster extent claim")
    anchor = "            let grant = effect.grant();\n            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < std::mem::size_of::<semio_framework_pixels::RasterImage>()"
    code = once(code, anchor, """            if !self.extent_claimed {
                self.fault = Some("raster result arrived without a validated extent claim");
                return CanvasRasterConversionStep::Fault("raster result arrived without a validated extent claim", Default::default());
            }
""" + anchor)

    start = code.index("        let Some(image) = self.image.as_ref().and_then")
    end = code.index("        let finalizer = semio_ui_prepared::PreparedRasterFinalize::new",start)
    code = code[:start] + """        if !matches!(effect.performed(1), Ok(true)) { self.fault = Some("raster transfer work refused"); return CanvasRasterConversionStep::Fault("raster transfer work refused", Default::default()) }
        let Some(image) = self.image.as_mut().and_then(|owner| owner.take_original()) else { self.fault = Some("raster image transfer refused"); return CanvasRasterConversionStep::Fault("raster image transfer refused", Default::default()); };
        let reservation = self.reservation.take().expect("validated raster reservation");
""" + code[end:]

    anchor = "    pub fn needs_preallocated_source(&self) -> bool {"
    code = once(code, anchor, """    fn pending_extent_claim(&self) -> Option<(u32, u32)> {
        if self.extent_claimed { return None }
        self.decoder.as_ref()?.original()?.decoded_extent()
    }

""" + anchor)
    code = once(code, "&& self.extent_claimed && self.decoder.as_ref()", "&& self.reservation.is_some() && self.decoder.as_ref()")
    for guard in [
        "if self.cleaning || self.fault.is_some() || self.unreconciled || !self.extent_claimed { return None }",
        "if self.cleaning || self.fault.is_some() || self.unreconciled || !self.extent_claimed { return Ok(None) }",
    ]:
        code = once(code, guard, guard.replace("!self.extent_claimed","self.reservation.is_none()"))
    guard = "|| !self.extent_claimed || self.image.is_some() || self.finalizer.is_some()"
    code = once(code, guard, "|| self.reservation.is_none() || self.pending_extent_claim().is_some() || self.image.is_some() || self.finalizer.is_some()")
    code = once(code, "            if !owner.extent_claimed {",
        "            if !owner.extent_claimed && (owner.reservation.is_none() || owner.pending_extent_claim().is_some()) {")
    assert code.count("reservation.try_claim_step(")==1
    edits[path] = code

    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_sha},
             "outputs": {**manifest["outputs"], **{path: sha256(value.encode()).hexdigest() for path,value in edits.items()}}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, digest in sorted(final["outputs"].items()):
            value = edits[part].encode() if part in edits else source.read("tree/" + part)
            assert sha256(value).hexdigest() == digest
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(name, sha256(result.read_bytes()).hexdigest())

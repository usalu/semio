from pathlib import Path
import tempfile
import subprocess
import sys

ticket=Path(__file__).parent
repo=Path.cwd()
original=repo/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📨️raster-data.rs"
source=original.read_text().split("#[cfg(test)]")[0]
source="\n".join(line for line in source.splitlines() if not line.startswith("//!") and not line.startswith("use super::") and line.strip()!="#[derive(semio_framework_value::RetireOwned)]")
source=source.replace("pub(crate) type RasterEncodedBytes = PagedBytes<RASTER_DATA_URI_BYTE_CAPACITY>;","")
source=source.replace("pub(crate) enum RasterData","pub enum RasterData")
source=source.replace("pub(crate) struct RasterDataCursor {","pub struct RasterDataCursor<const N:usize> {")
source=source.replace("output: Option<RasterEncodedBytes>,","output: Option<PagedBytes<N>>,\n    expected_prefix: &'static [u8],")
source=source.replace("impl RasterDataCursor {","impl<const N:usize> RasterDataCursor<N> {")
start=source.index("fn prefix(mime:")
end=source.index("fn invalid(",start)
source=source[:start]+source[end:]
source=source.replace("pub(crate) fn new(mime: RasterDecodeMime, data: &RasterData<'_>)", "pub fn new(expected_prefix:&'static [u8], maximum_encoded:usize, data: &RasterData<'_>)")
source=source.replace("let prefix_length = prefix(mime).len();","let prefix_length = expected_prefix.len();\n        if prefix_length == 0 || prefix_length > CHUNK { return Err(invalid(\"invalid expected prefix\")); }")
source=source.replace("source.1 > RASTER_DATA_URI_BYTE_CAPACITY","source.1 > maximum_encoded || source.1 > N")
source=source.replace("pending_at: 0, pending_end: 0, output: Some(Default::default()),","pending_at: 0, pending_end: 0, output: Some(Default::default()), expected_prefix,")
source=source.replace("pub(crate) fn advance(&mut self, mime: RasterDecodeMime, data:", "pub fn advance(&mut self, data:")
source=source.replace("Some(prefix(mime))","Some(self.expected_prefix)")
source=source.replace("pub(crate) fn", "pub fn")
source=source.replace("RasterEncodedBytes", "PagedBytes<N>")
assert "RasterDecodeMime" not in source and "RASTER_DATA_URI_BYTE_CAPACITY" not in source
assert "semio_framework_value::RetireOwned" not in source
shim=(ticket/"paged-base64-source-shape.rs").read_text()
with tempfile.TemporaryDirectory(prefix="paged-base64-shape-",dir=ticket/"🗑️generated") as d:
    work=Path(d);rs=work/"shape.rs";rs.write_text(shim+"\nmod candidate {\n"+source+"\n}\n")
    rustc=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-A","warnings","--crate-type=lib","--crate-name","paged_base64_shape","--emit=metadata",str(rs)]
    for target in ("native","wasm32-wasip2"):
        args=rustc+(["--target",target] if target!="native" else [])+["-o",str(work/(target+".rmeta"))]
        subprocess.run(args,check=True)
print("Source-only candidate shape: native and Wasip2 metadata; all effect shims unimplemented")

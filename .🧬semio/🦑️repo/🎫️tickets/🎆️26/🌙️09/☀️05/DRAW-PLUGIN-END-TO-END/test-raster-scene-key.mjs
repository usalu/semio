import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import isEqual from "lodash/isEqual.js";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any");
const fixture = (await Bun.file(join(root, "🧪️tests/🧫️fixtures/🎬️scene/🩹️patch/🔣️.json")).json()).compactRaster;
assert.deepEqual(fixture.roots.map(root => isEqual(Buffer.from(fixture.roots[0], "hex"), Buffer.from(root, "hex"))), fixture.patchable);
const source = await Bun.file(join(root, "🧬️schema/🎬️scene/🔑️keys/🦀️.rs")).text();
const digest = source.slice(source.indexOf("#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]"), source.indexOf(" fn debug("))
  .replace(/struct DebugSink[^\n]*\nimpl Write for DebugSink[^\n]*\n/u, "");
const phase = source.match(/  2=>\{\n([\s\S]*?)\n  \}\n  _=>/u)?.[1];
assert(phase?.includes("document.asset_at("));
const scaffold = `
trait Utf8Text { fn text_bytes(&self)->usize; fn text_chunk_count(&self)->usize; fn text_chunk(&self,index:usize)->Option<&str>; }
impl Utf8Text for str { fn text_bytes(&self)->usize{self.len()} fn text_chunk_count(&self)->usize{1} fn text_chunk(&self,index:usize)->Option<&str>{(index==0).then_some(self)}}
${digest}
}
struct BlobReference<'a>{version:u8,root:&'a str,size:u64,pages:u32}
struct Raster<'a>{blob:BlobReference<'a>}
struct Asset<'a>{width:u32,height:u32,samples:Vec<[u8;4]>,blob:Option<Raster<'a>>}
struct Document<'a>{asset:Asset<'a>}
impl Document<'_>{fn asset_count(&self)->usize{1}fn asset_at(&self,index:usize)->Option<(&str,&Asset<'_>)>{(index==0).then_some(("asset",&self.asset))}}
struct Scan{assets:SourceDigest,asset_at:usize,sample_at:usize,phase:u8}
impl Scan {
 fn step(&mut self, document:&Document<'_>)->(bool,u64) {
 ${phase}
 }
}
fn key(root:&str)->SourceDigest{
 let document=Document{asset:Asset{width:${fixture.extent.width},height:${fixture.extent.height},samples:Vec::new(),blob:Some(Raster{blob:BlobReference{version:1,root,size:${fixture.extent.size},pages:${fixture.extent.pages}}})}};
 let mut scan=Scan{assets:SourceDigest::start(),asset_at:0,sample_at:0,phase:2};
 for _ in 0..4{if scan.step(&document).0{return scan.assets}}
 panic!("Asset scan failed to finish")
}
fn main(){
 let roots=${JSON.stringify(fixture.roots)};
 let expected=${JSON.stringify(fixture.patchable)};
 for (root,wanted) in roots.into_iter().zip(expected){assert_eq!(key(roots[0])==key(root),wanted)}
}
`;
const work = join(ticket, "🗑️generated");
const entry = join(work, "raster-scene-key-native.rs");
const binary = join(work, process.platform === "win32" ? "raster-scene-key.exe" : "raster-scene-key");
await Bun.write(entry, scaffold.replaceAll("text(&blob.blob.root)", "text(blob.blob.root)"));
const rust = Bun.spawnSync(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"]);
assert.equal(rust.exitCode, 0, rust.stderr.toString());
const compile = Bun.spawnSync([rust.stdout.toString().trim(), "--edition=2021", "-A", "dead_code", entry, "-o", binary]);
assert.equal(compile.exitCode, 0, compile.stderr.toString());
const checked = Bun.spawnSync([binary]);
assert.equal(checked.exitCode, 0, checked.stderr.toString());
console.log("Live raster key scan agrees with the independent compact-extent fixtures");

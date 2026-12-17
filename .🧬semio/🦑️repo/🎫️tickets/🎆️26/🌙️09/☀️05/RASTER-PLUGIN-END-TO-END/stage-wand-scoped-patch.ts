import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createTwoFilesPatch } from "diff";

const pixels = "🧰️framework/🔨️modules/🔲️pixels/✍️editing/🦀️.rs";
const source = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-source/🦀️.rs";
const selection = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️select-pixels/🦀️.rs";
const expected: Record<string, string> = {
  [pixels]: "dca1a86f0f170eea99369c3f7536ae531d10141ea9578cef8c26caf54bbc3e19",
  [source]: "5dd0e487ff95f265f833bd78912f0c8c0d5e7736a4f562def40975b21391f00c",
  [selection]: "681a59ce214e76040a7db63bc2ae3055a7d53e0aafe68b610545c6771bcb1d71",
};
const originals = new Map<string, string>();
for (const path of Object.keys(expected)) {
  const text = await readFile(path, "utf8");
  const hash = new Bun.CryptoHasher("sha256").update(text).digest("hex");
  if (hash !== expected[path]) throw new Error(`Source changed: ${path}, expected ${expected[path]}, got ${hash}`);
  originals.set(path, text);
}
function replaceOnce(text: string, from: string, to: string): string {
  const first = text.indexOf(from);
  if (first < 0 || text.indexOf(from, first + from.length) >= 0) throw new Error(`Expected exactly one source seam: ${from.slice(0, 100)}`);
  return text.slice(0, first) + to + text.slice(first + from.length);
}

let flood = originals.get(pixels)!;
flood = replaceOnce(flood, "    source:Option<crate::retirement::RasterLease>,\n    width:usize,", "    source:Option<crate::retirement::RasterLease>,\n    scoped:bool,\n    width:usize,");
flood = replaceOnce(flood, "Ok(Self {source:None,width:width as usize,count,seed:", "Ok(Self {source:None,scoped:false,width:width as usize,count,seed:");
flood = replaceOnce(flood, "    pub fn advance(&mut self,budget:usize)->Result<PixelProgress,PixelEditError>{self.advance_selected(budget,None)}\n    pub fn advance_selected(&mut self,budget:usize,selection:Option<&[u8]>)->Result<PixelProgress,PixelEditError>{", `    /// 🌊️ Captures only the scoped seed; the original owner must lend the same frame on each turn.
    pub fn new_scoped(width:u32,height:u32,frame:&[u8],x:u32,y:u32,tolerance:u8)->Result<Self,PixelEditError>{
        let count=validate_extent(width,height)?;if x>=width||y>=height||frame.len()!=count*4{return Err(PixelEditError::Invalid("Invalid scoped flood source"));}
        let seed=(y as usize*width as usize+x as usize)*4;let target=frame[seed..seed+4].try_into().map_err(|_|PixelEditError::Invalid("Invalid scoped flood seed"))?;
        let mut job=Self::uniform(width,height,target,x,y,tolerance)?;job.scoped=true;Ok(job)
    }
    pub fn advance(&mut self,budget:usize)->Result<PixelProgress,PixelEditError>{self.advance_selected(budget,None)}
    pub fn advance_selected(&mut self,budget:usize,selection:Option<&[u8]>)->Result<PixelProgress,PixelEditError>{
        if self.scoped{return Err(PixelEditError::Invalid("Scoped flood requires original frame"));}
        self.advance_source(budget,selection,None)
    }
    /// 🌊️ Lends the caller-validated original frame only for this bounded turn.
    pub fn advance_scoped(&mut self,budget:usize,selection:Option<&[u8]>,frame:&[u8])->Result<PixelProgress,PixelEditError>{
        if !self.scoped||frame.len()!=self.count*4{return Err(PixelEditError::Invalid("Invalid scoped flood frame"));}
        self.advance_source(budget,selection,Some(frame))
    }
    fn advance_source(&mut self,budget:usize,selection:Option<&[u8]>,frame:Option<&[u8]>)->Result<PixelProgress,PixelEditError>{`);
flood = replaceOnce(flood, "            if self.source.as_ref().is_some_and(|source|source.pixels[index*4..index*4+4].iter().zip(self.target).any(|(a,b)|a.abs_diff(b)>self.tolerance)){continue;}", "            if frame.or_else(||self.source.as_ref().map(|source|source.pixels.as_slice())).is_some_and(|source|source[index*4..index*4+4].iter().zip(self.target).any(|(a,b)|a.abs_diff(b)>self.tolerance)){continue;}");

let owner = originals.get(source)!;
owner = replaceOnce(owner, "    pixels: Option<Vec<u8>>,\n}", "    pixels: Option<Vec<u8>>,\n    scoped: Option<semio_framework_value::retirement::arc_custody::ArcLease<SemioImageSnapshot>>,\n}");
owner = replaceOnce(owner, "SourceOwned { descriptor, pixels: Some(Vec::new()) }", "SourceOwned { descriptor, pixels: Some(Vec::new()), scoped: None }");
owner = replaceOnce(owner, "    /// 🌱️ Copies `image`, the previous preview", `    /// 📏️ Quotes the scoped Arc lease without reserving another pixel backing.
    pub fn scoped_demands(&self)->Result<semio_framework_value::RetirementDemand,ValueError>{
        let owned=self.owned.as_ref().ok_or_else(||source_error("pixel source owner is missing"))?;
        Ok(if owned.scoped.is_some(){Default::default()}else{semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value::retirement::arc_custody::ArcLease<SemioImageSnapshot>>>(),depth:1,..Default::default()}})
    }

    /// 🌊️ Retains the exact snapshot-owned pixel frame without copying its payload.
    pub fn admit_scoped_pixels(&mut self,base:&RasterSnapshot,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{
        if self.closing||self.phase!=2||base as *const RasterSnapshot as usize!=self.base_binding{return Err(source_error("scoped pixel source identity changed"))}
        let owned=self.owned.as_mut().ok_or_else(||source_error("pixel source owner is missing"))?;
        if owned.descriptor.mask||owned.descriptor.target!="pixels"{return Err(source_error("scoped source requires a pixel target"))}
        if owned.scoped.is_some(){return Ok(RetainedCloneStep::Complete(Default::default()))}
        let key=owned.descriptor.image_key.as_deref().ok_or_else(||source_error("scoped source requires an image"))?;
        let bytes=size_of::<Option<semio_framework_value::retirement::arc_custody::ArcLease<SemioImageSnapshot>>>();
        if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(RetainedCloneStep::Progress(Default::default()))}
        let image=source_image(base,key)?;
        if image.width!=owned.descriptor.width||image.height!=owned.descriptor.height||image.frames.first().is_none_or(|frame|Some(frame.rgba8.as_ptr() as usize)!=self.frame_binding||frame.rgba8.len()!=image.width as usize*image.height as usize*4){return Err(source_error("scoped pixel frame changed"))}
        owned.scoped=Some(semio_framework_value::retirement::arc_custody::ArcLease::new(image));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }

    /// 🪪️ Lends only the retained frame belonging to the original snapshot child.
    pub fn scoped_pixels(&self,base:&RasterSnapshot)->Result<&[u8],ValueError>{
        if self.closing||base as *const RasterSnapshot as usize!=self.base_binding{return Err(source_error("scoped pixel snapshot changed"))}
        let owned=self.owned.as_ref().ok_or_else(||source_error("pixel source owner is missing"))?;
        let key=owned.descriptor.image_key.as_deref().ok_or_else(||source_error("scoped source key is missing"))?;
        let held=owned.scoped.as_ref().and_then(|lease|lease.0.as_ref()).ok_or_else(||source_error("scoped source lease is missing"))?;
        let current=base.assets.get(key).and_then(|asset|asset.local_owner.as_deref()).and_then(|owner|owner.downcast_ref::<SemioImageSnapshot>()).ok_or_else(||source_error("scoped source child is missing"))?;
        let frame=held.frames.first().ok_or_else(||source_error("scoped source frame is missing"))?;
        if !std::ptr::eq(held.as_ref(),current)||held.width!=owned.descriptor.width||held.height!=owned.descriptor.height||Some(frame.rgba8.as_ptr() as usize)!=self.frame_binding||frame.rgba8.len()!=held.width as usize*held.height as usize*4{return Err(source_error("scoped source frame changed"))}
        Ok(&frame.rgba8)
    }

    /// 🌱️ Copies ${String.fromCharCode(96)}image${String.fromCharCode(96)}, the previous preview`);

let select = originals.get(selection)!;
select = replaceOnce(select, "    fn flood_source_demand(&self)->Result<RetirementDemand,ValueError>{\n        if self.pending_flood_source.is_some(){", "    fn flood_source_demand(&self)->Result<RetirementDemand,ValueError>{\n        if self.request.as_ref().is_some_and(|request|request.method==\"wand\"&&request.target==\"pixels\"&&request.expected_image_key.is_some()){return Ok(RetirementDemand{copy_bytes:size_of::<Option<PixelFloodSelectionJob>>(),capacity_bytes:self.count()*6,depth:1,..Default::default()});}\n        if self.pending_flood_source.is_some(){");
select = replaceOnce(select, "if matches!(self.stage,2|11){if let Some(source)=&self.source{return if self.stage==11{source.geometry_demands(maximum_copy_bytes)}else{source.demands(maximum_copy_bytes)};}", "if matches!(self.stage,2|11){if let Some(source)=&self.source{return if self.stage==11{source.geometry_demands(maximum_copy_bytes)}else if self.request.as_ref().is_some_and(|request|request.method==\"wand\"&&request.target==\"pixels\"&&request.expected_image_key.is_some()){source.scoped_demands()}else{source.demands(maximum_copy_bytes)};}");
select = replaceOnce(select, "                let step=source.advance(snapshot,grant)?;let done=matches!(step,RetainedCloneStep::Complete(_));receipt=match step{RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress)=>progress};", "                let scoped=self.request.as_ref().is_some_and(|request|request.method==\"wand\"&&request.target==\"pixels\"&&request.expected_image_key.is_some());\n                let step=if scoped{source.admit_scoped_pixels(snapshot,grant)?}else{source.advance(snapshot,grant)?};let done=matches!(step,RetainedCloneStep::Complete(_));receipt=match step{RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress)=>progress};");
select = replaceOnce(select, "let progress=flood.advance(budget);self.pixel_writes=Some(flood.last_write_bytes());", "let scoped=self.request.as_ref().is_some_and(|request|request.method==\"wand\"&&request.target==\"pixels\"&&request.expected_image_key.is_some());let progress=if scoped{let frame=self.source.as_ref().ok_or_else(||refused(\"raster-selection-source-missing\"))?.scoped_pixels(snapshot)?;flood.advance_scoped(budget,None,frame)}else{flood.advance(budget)};self.pixel_writes=Some(flood.last_write_bytes());");
select = replaceOnce(select, "        let demand=self.flood_source_demand()?;\n        let grant=cx.retained_grant();", `        let grant=cx.retained_grant();
        let scoped=self.request.as_ref().is_some_and(|request|request.method=="wand"&&request.target=="pixels"&&request.expected_image_key.is_some());
        if scoped{
            let demand=RetirementDemand{copy_bytes:size_of::<Option<PixelFloodSelectionJob>>(),capacity_bytes:self.count()*6,depth:1,..Default::default()};
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)||cx.fuel_remaining()==0{return Ok(())}
            let request=self.request.as_ref().ok_or_else(||value_refused("raster-selection-request-missing"))?;
            let frame=self.source.as_ref().ok_or_else(||value_refused("raster-selection-source-missing"))?.scoped_pixels(snapshot)?;
            let first=self.points[0];
            let mut job=PixelFloodSelectionJob::new_scoped(request.width,request.height,frame,first[0].floor() as u32,first[1].floor() as u32,config.fill_tolerance.min(255) as u8).map_err(|_|refused("raster-selection-flood-invalid"))?;
            let reserved=job.reserve_queue();let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:job.storage_capacity_bytes(),..Default::default()};
            self.flood=Some(job);cx.consume_fuel(1);cx.consume_retained(progress)?;reserved.map_err(|_|refused("raster-selection-reservation-failed"))?;self.stage=3;return Ok(())
        }
        let demand=self.flood_source_demand()?;`);

export const staged = [[pixels, flood], [source, owner], [selection, select]];
for (const [path, text] of staged) {
  const parsed = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2021", "--config", "skip_children=true", "--emit", "stdout"], { stdin: Buffer.from(text), stdout: "ignore", stderr: "pipe" });
  if (parsed.exitCode !== 0) throw new Error(`Staged Rust syntax failed for ${path}: ${parsed.stderr.toString()}`);
}
const patch = staged.map(([path, text]) => createTwoFilesPatch(`a/${path}`, `b/${path}`, originals.get(path)!, text, "", "", { context: 3 })).join("\n");
await writeFile(join(import.meta.dir, "wand-scoped-integration.patch"), patch);
await writeFile(join(import.meta.dir, "wand-scoped-source-hashes.json"), JSON.stringify(expected, null, 2) + "\n");
console.log(`Staged scoped patch against ${Object.keys(expected).length} verified source hashes`);

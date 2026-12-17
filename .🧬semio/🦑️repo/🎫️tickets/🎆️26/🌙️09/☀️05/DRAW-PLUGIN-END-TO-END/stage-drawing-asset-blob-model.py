from pathlib import Path
import difflib,re,subprocess,sys
ticket,model,host=map(Path,sys.argv[1:4])
artifact=model.parents[4]
files={}
def edit(path,old,new):
    before,contents=files.get(path,(path.read_text(),path.read_text()))
    if contents.count(old)!=1:
        raise ValueError(f"{path}: expected one occurrence of {old!r}, got {contents.count(old)}")
    files[path]=(before,contents.replace(old,new))

p=model/"🦀️.rs"
before=p.read_text()
a=before.index("pub struct DrawingImageAsset {")
b=before.index("\n#[derive(",a)
old=before[a:b]
new='''pub struct DrawingImageAsset {
    pub width: u32,
    pub height: u32,
    pub samples: semio_framework_value_persistent::list::PagedList<[u8; 4], {usize::MAX}>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[dsl(block)]
    pub blob: Option<raster_blob_wire::DrawingRasterBlobReference>,
}

impl DrawingImageAsset {
    /// 🖼️ Constructs a stored asset descriptor independently of mounted raster samples.
    pub fn from_blob(blob: raster_blob_wire::DrawingRasterBlobReference) -> Self {
        Self { width: blob.width, height: blob.height, samples: Default::default(), blob: Some(blob) }
    }

    /// 🔎️ Checks exact sample or blob custody and the declared dimensions.
    pub fn valid_storage(&self) -> bool {
        if let Some(blob) = &self.blob {
            return self.samples.is_empty() && blob.width == self.width && blob.height == self.height && blob.checked().is_ok();
        }
        let count = u64::from(self.width) * u64::from(self.height);
        count != 0 && usize::try_from(count).is_ok_and(|count| self.samples.len() == count)
    }

    /// 💾️ Counts the owned compact descriptor backing separately from inline samples.
    pub fn blob_backing(&self) -> (usize, usize) {
        self.blob.as_ref().map_or((0, 0), |reference| {
            let root = &reference.blob.root;
            (root.chunks.capacity() + 1, root.chunks.allocated_bytes() + root.len())
        })
    }
}

/// ♻️ Preserves the existing plain-page sample retirement path inside the asset record.
pub struct DrawingRgbaSamples(semio_framework_value_persistent::list::PagedList<[u8; 4], {usize::MAX}>);

impl semio_framework_value::RetireOwned for DrawingRgbaSamples {
    type RetirementCursor = semio_framework_value::retirement::PagedListRetirement<[u8; 4], {usize::MAX}>;
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::PagedListRetirement::from_plain_pages(self.0).ok().expect("RGBA samples are plain")
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { semio_framework_value::RetireOwned::retirement_cold_bytes(&self.0) }
    fn retirement_cold_release(self) -> Result<usize, Self> {
        semio_framework_value::RetireOwned::retirement_cold_release(self.0).map_err(Self)
    }
    fn controlled_retirement_supported() -> bool { true }
}

impl semio_framework_value::RetireOwned for DrawingImageAsset {
    type RetirementCursor = <(DrawingRgbaSamples, Option<raster_blob_wire::DrawingRasterBlobReference>) as semio_framework_value::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        (DrawingRgbaSamples(self.samples), self.blob).retirement_seed()
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> {
        semio_framework_value::RetireOwned::retirement_cold_bytes(&self.samples)?
            .checked_add(semio_framework_value::RetireOwned::retirement_cold_bytes(&self.blob)?)
    }
    fn retirement_cold_release(self) -> Result<usize, Self> {
        if let Some(bytes) = self.retirement_cold_bytes() { drop(self); Ok(bytes) } else { Err(self) }
    }
    fn controlled_retirement_supported() -> bool { true }
}
'''
edit(p,old,new)
c=0
for rust in artifact.rglob("*.rs"):
    if rust==p: continue
    s=rust.read_text()
    pattern=r"(DrawingImageAsset\s*\{)([^{}]*\b(?:samples\s*:|samples(?=\s*[},]))[^{}]*)(\})"
    def replace(m):
        global c
        body=m.group(2)
        if "width" not in body or "height" not in body or "blob" in body: return m.group(0)
        c+=1
        tail=len(body)-len(body.rstrip())
        front=body.rstrip()
        return m.group(1)+front.rstrip(",")+",blob:None"+body[len(body)-tail:]+m.group(3)
    after=re.sub(pattern,replace,s)
    if after!=s: files[rust]=(s,after)
assert c>=11,c
path=model/"✅️validation/🦀️.rs"
edit(path,'Target::Asset(asset)=>{let count=u64::from(asset.width)*u64::from(asset.height);require(count>0&&usize::try_from(count).is_ok_and(|count|count==asset.samples.len()),"Drawing asset dimensions and intrinsic RGBA sample count must agree.")?}', 'Target::Asset(asset)=>{require(asset.valid_storage(),"Drawing asset dimensions and intrinsic RGBA storage must agree.")?}')
path=model.parents[1]/"🧱️structure/🧬️schema/🧬️mutations/📥️import-image-asset/🦠️mutation/🦀️.rs"
edit(path,'self.asset.width==0 || self.asset.height==0 || (self.asset.width as usize).checked_mul(self.asset.height as usize)!=Some(self.asset.samples.len())','!self.asset.valid_storage()')
path=host/"🪜️candidate-step/🦀️.rs"
edit(path,'value.asset.width==0 || value.asset.height==0 || (value.asset.width as usize).checked_mul(value.asset.height as usize)!=Some(value.asset.samples.len())','!value.asset.valid_storage()')
edit(path,'if self.asset_clone.is_none(){self.workset.as_mut().ok_or("drawing-store.mutation-workset-missing")?.admit_clone(value.asset.samples.len()+1,value.asset.samples.allocated_bytes().checked_add(size_of::<DrawingImageAsset>()).ok_or("drawing-store.asset-size-overflow")?)?;}','''if self.asset_clone.is_none(){
                    let (items, bytes) = value.asset.blob_backing();
                    let items = value.asset.samples.len().checked_add(1 + items).ok_or("drawing-store.asset-size-overflow")?;
                    let bytes = value.asset.samples.allocated_bytes().checked_add(size_of::<DrawingImageAsset>() + bytes).ok_or("drawing-store.asset-size-overflow")?;
                    self.workset.as_mut().ok_or("drawing-store.mutation-workset-missing")?.admit_clone(items, bytes)?;
                }''')
path=host/"📐️footprint/🦀️.rs"
edit(path,'if let DrawingRecordFootprintSource::Asset(_,value)=source{self.add(value.samples.capacity().checked_add(1).ok_or("drawing-store.record-footprint-item-overflow")?,value.samples.allocated_bytes())?;}','''if let DrawingRecordFootprintSource::Asset(_,value)=source{
                    self.add(value.samples.capacity().checked_add(1).ok_or("drawing-store.record-footprint-item-overflow")?,value.samples.allocated_bytes())?;
                    let (items, bytes) = value.blob_backing();
                    self.add(items, bytes)?;
                }''')
path=host/"🔏️digest/🧾️mutation-digest/🦀️.rs"
edit(path,'else{self.finish(digest,cx)}}\n            },\n            DrawingMutation::ReorderLayer','''else if let Some(blob)=value.asset.blob.as_ref().filter(|_| self.phase==5) {
                    let blob=blob.checked().map_err(|_|"drawing-store.asset-invalid")?.blob;
                    let mut record=[0;45];
                    record[0]=blob.version;
                    record[1..33].copy_from_slice(&blob.root);
                    record[33..41].copy_from_slice(&blob.size.to_be_bytes());
                    record[41..].copy_from_slice(&blob.pages.to_be_bytes());
                    self.credit.observe(digest,7,&record,cx)?;
                    self.phase=6;
                    Ok(false)
                }else{self.finish(digest,cx)}}
            },
            DrawingMutation::ReorderLayer''')
p=model/"🟦️.ts"
edit(p,'export type DrawingAssets=OriginalRecord<DrawingImageAsset>;','''export type DrawingAssets=OriginalRecord<DrawingImageAsset>;
import { parseDrawingRasterBlobReference, type DrawingRasterBlobReference } from "./🖼️raster-blob/🟦️.ts";''')
edit(p,'samples:[number,number,number,number][]}', 'samples:[number,number,number,number][];blob?:DrawingRasterBlobReference}')
edit(p,' if(Object.keys(row).length!==3 || Object.keys(row).some(key=>!["width","height","samples"].includes(key)))drawingDrawingArtifactGuardReject(at,"image asset has unexpected fields");',' if(Object.keys(row).some(key=>!["width","height","samples","blob"].includes(key)))drawingDrawingArtifactGuardReject(at,"image asset has unexpected fields");')
edit(p,' if(BigInt(source.length)!==BigInt(width)*BigInt(height))drawingDrawingArtifactGuardReject(at,"image sample count differs from dimensions");',''' if(Object.hasOwn(row,"blob")){
  const blob=parseDrawingRasterBlobReference(row.blob);
  if(source.length!==0||blob.width!==width||blob.height!==height)drawingDrawingArtifactGuardReject(at,"image dimensions differ from blob storage");
  return {width,height,samples:[],blob};
 }
 if(BigInt(source.length)!==BigInt(width)*BigInt(height))drawingDrawingArtifactGuardReject(at,"image sample count differs from dimensions");''')
p=model/"🔣️.json"
s=p.read_text()
a=s.index('    "DrawingImageAsset":')
b=s.index('    "DrawingArtboard":',a)
old=s[a:b]
import json
reference=json.loads((model/"🖼️raster-blob/🔣️.json").read_text())
reference.pop("$schema")
reftext=json.dumps({"DrawingRasterBlobReference":reference},ensure_ascii=False,indent=2).splitlines()[1:-1]
reference_line="\n".join("  "+line for line in reftext)+",\n"
descriptor=json.loads("{"+old.rstrip().removesuffix(",")+"}")["DrawingImageAsset"]
descriptor["properties"]["blob"]={"$ref":"#/$defs/DrawingRasterBlobReference"}
descriptor["allOf"]=[{"if":{"required":["blob"]},"then":{"properties":{"samples":{"maxItems":0}}}}]
descriptor["description"]="Ordered inline RGBA samples or a verified compact raster blob reference for the same dimensions."
desc_line="\n".join("  "+line for line in json.dumps({"DrawingImageAsset":descriptor},ensure_ascii=False,indent=2).splitlines()[1:-1])+",\n"
edit(p,old,reference_line+desc_line)
p=model/"🔗️.graphql"
edit(p,'  samples: [[Int!]!]!\n}', '''  samples: [[Int!]!]!
  blob: DrawingRasterBlobReference
}

enum DrawingRasterFormat { rgba8 }

type DrawingRasterBlobReference {
  width: UInt32!
  height: UInt32!
  format: DrawingRasterFormat!
  blob: DrawingBlobReference!
}

type DrawingBlobReference {
  version: UInt32!
  root: String!
  size: UInt32!
  pages: UInt32!
}''')
p=model/"🛰️.proto"
old=p.read_text()
a=old.index("message DrawingImageAsset {")
b=old.index("}",a)+1
record=old[a:b]
edit(p,record,record[:-1]+'''  DrawingRasterBlobReference blob = 4;
}

message DrawingRasterBlobReference {
  uint32 width = 1;
  uint32 height = 2;
  string format = 3;
  DrawingBlobReference blob = 4;
}

message DrawingBlobReference {
  uint32 version = 1;
  string root = 2;
  uint64 size = 3;
  uint32 pages = 4;
}''')
sqlite=model.parent/"🚪️io/🪶️sqlite/📸️snapshot"
p=sqlite/"🗄️.sql"
edit(p,'height INTEGER NOT NULL CHECK(height BETWEEN 0 AND 4294967295));','height INTEGER NOT NULL CHECK(height BETWEEN 0 AND 4294967295), blob_root TEXT CHECK(blob_root IS NULL OR (length(blob_root)=64 AND blob_root NOT GLOB \'*[^0-9a-f]*\')));')
p=sqlite/"🦀️.rs"
edit(p,'use crate::DrawingImageAsset;', '''use crate::DrawingImageAsset;
use crate::raster_blob::{BLOB_PAYLOAD_BYTES, MAX_BLOB_BYTES};
use crate::raster_blob_wire::{DrawingBlobReference, DrawingRasterBlobReference, DrawingRasterFormat};''')
edit(p,'  p.check_rows(v.samples.len())?;let asset=p.insert("draw_asset",&[Cell::Integer(1),Cell::Integer(ordinal(i)?),Cell::PagedText(key),Cell::Integer(i64::from(v.width)),Cell::Integer(i64::from(v.height))])?;', '''   let root = match &v.blob {
       Some(blob) if v.valid_storage() => Cell::PagedText(&blob.blob.root),
       Some(_) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Draw image blob storage")),
       None => Cell::Null,
   };
   p.check_rows(v.samples.len())?;let asset=p.insert("draw_asset",&[Cell::Integer(1),Cell::Integer(ordinal(i)?),Cell::PagedText(key),Cell::Integer(i64::from(v.width)),Cell::Integer(i64::from(v.height)),root])?;''')
edit(p,'if u64::from(v.width)*u64::from(v.height)!=v.samples.len() as u64','if v.blob.is_none() && u64::from(v.width)*u64::from(v.height)!=v.samples.len() as u64')
edit(p,'("draw_asset",6)', '("draw_asset",7)')
edit(p,'  if u64::from(width)*u64::from(height)!=rows.len() as u64{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw image sample count"));}', '''   if !Reader::null(row,6)? {
       let size = (u64::from(width) * u64::from(height)).checked_mul(4).filter(|size| *size <= MAX_BLOB_BYTES)
           .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "Draw image blob extent"))?;
       if !rows.is_empty() {
           return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Draw image blob has inline samples"));
       }
       let root = row.text(6)?;
       if root.len() != 64 || !root.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
           return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Draw image blob root"));
       }
       r.control.reserve_reconstruction(root.len())?;
       let root = r.control.allocation_stage(SqliteSnapshotPhase::ReconstructSnapshot, |remaining, progress, allocation| {
           let mut callback = |event: semio_framework_value_native_owned::native_decoding::NativeDecodeProgress| progress(event.completed, event.total);
           let mut native = allocation.decode(remaining, &mut callback);
           let root = semio_framework_value::paged::PagedUtf8::try_from_str_controlled(root, &mut native);
           (root, native.owned_bytes())
       })??;
       let blob = DrawingRasterBlobReference { width, height, format: DrawingRasterFormat::Rgba8, blob: DrawingBlobReference {
           version: 1, root, size, pages: size.div_ceil(BLOB_PAYLOAD_BYTES) as u32,
       }};
       let asset = DrawingImageAsset::from_blob(blob);
       if !asset.valid_storage() {
           return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Draw image blob storage"));
       }
       s.assets.insert(key,asset);
       continue;
   }
   if u64::from(width)*u64::from(height)!=rows.len() as u64{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw image sample count"));}''')
p=sqlite/"🟦️.ts"
edit(p,'import {DrawingAssetsOwner,type DrawingImageAsset} from \'../../../🧬️schema/🟦️.ts\';', '''import {DrawingAssetsOwner,type DrawingImageAsset} from '../../../🧬️schema/🟦️.ts';
import { parseDrawingRasterBlobReference } from "../../../🧬️schema/🖼️raster-blob/🟦️.ts";''')
edit(p,'  if(BigInt(samples.length)!==width*height)throw Error("Draw image sample count");\n  p.checkRowsAdditional(samples.length);const asset=await put("asset",[1n,BigInt(i),key,width,height]);','''   const blob=value.blob===undefined?undefined:parseDrawingRasterBlobReference(value.blob);
   if(blob&&(samples.length!==0||BigInt(blob.width)!==width||BigInt(blob.height)!==height))throw Error("Draw image blob storage");
   if(!blob&&BigInt(samples.length)!==width*height)throw Error("Draw image sample count");
   p.checkRowsAdditional(samples.length);const asset=await put("asset",[1n,BigInt(i),key,width,height,blob?.blob.root??null]);''')
edit(p,'  if(BigInt(source.length)!==width*height)throw Error("Draw image sample count");','''   if(row.values[6]!==null){
    if(source.length)throw Error("Draw image blob has inline samples");
    const size=width*height*4n;
    const blob=parseDrawingRasterBlobReference({width:Number(width),height:Number(height),format:"rgba8",
      blob:{version:1,root:string(row,6),size:Number(size),pages:Number((size+65479n)/65480n)}});
    assetOwner.append(key,{width:Number(width),height:Number(height),samples,blob});
    continue;
   }
   if(BigInt(source.length)!==width*height)throw Error("Draw image sample count");''')
p=model/"📸️snapshot/🦀️.rs"
edit(p,'impl Default for DrawingSnapshot {','''impl DrawingSnapshot {
    /// 📦️ Borrows checked blob references from this exact typed snapshot in asset-key order.
    pub fn raster_blob_references(&self) -> impl Iterator<Item=Result<crate::raster_blob::BlobReference, crate::raster_blob::RasterError>> + '_ {
        self.assets.iter().filter_map(|(_, asset)| {
            asset.blob.as_ref().map(|reference| {
                if asset.valid_storage() {
                    reference.checked().map(|reference| reference.blob)
                } else {
                    Err(crate::raster_blob::RasterError::InvalidReference)
                }
            })
        })
    }
}

impl Default for DrawingSnapshot {''')
p=model/"🧬️mutations/🦀️.rs"
edit(p,'//#endregion 🔖️Mutations','''//#endregion 🔖️Mutations

impl DrawingMutation {
    /// 📦️ Extracts checked raster content from one exact stored forward or inverse mutation.
    pub fn raster_blob_reference(&self) -> Result<Option<semio_s_artifact_draw_drawing_model::raster_blob::BlobReference>, semio_s_artifact_draw_drawing_model::raster_blob::RasterError> {
        let Self::ImportImageAsset(value) = self else { return Ok(None); };
        let Some(reference) = &value.asset.blob else { return Ok(None); };
        if !value.asset.valid_storage() {
            return Err(semio_s_artifact_draw_drawing_model::raster_blob::RasterError::InvalidReference);
        }
        reference.checked().map(|reference| Some(reference.blob))
    }
}
''')
p=model/"🧬️mutations/🦀️.rs"
edit(p,"//#endregion 🔖️Mutations\n\nimpl DrawingMutation {","""//#endregion 🔖️Mutations

/// 📦️ Borrows one typed content reference or quarantined operation from an exact archive turn.
pub enum DrawingArchiveBlobStep<'a> {
    Root(semio_s_artifact_draw_drawing_model::raster_blob::BlobReference),
    Quarantined(&'a protocol::MutationEnvelope),
    Continue,
}

/// 📋️ Tracks archive positions while the caller retains the exact typed envelope.
#[derive(Default)]
pub struct DrawingArchiveBlobCursor {
    asset: usize,
    edit: usize,
    operation: usize,
    conflict: usize,
    quarantined: usize,
}

impl DrawingArchiveBlobCursor {
    /// 📦️ Restores positions held by the archive planner without attaching another source.
    pub fn from_positions([asset, edit, operation, conflict, quarantined]: [usize; 5]) -> Self {
        Self { asset, edit, operation, conflict, quarantined }
    }

    /// 📦️ Returns caller-owned positions after advancing the exact archive.
    pub fn positions(&self) -> [usize; 5] {
        [self.asset, self.edit, self.operation, self.conflict, self.quarantined]
    }
    /// 📦️ Visits one genesis asset, committed operation, or quarantined envelope per advance.
    pub fn step<'a>(&mut self, envelope: &'a store::os_store::store_schema::ArtifactEnvelopeOwners<DrawingSnapshot, DrawingMutation>,
    ) -> Option<Result<DrawingArchiveBlobStep<'a>, semio_s_artifact_draw_drawing_model::raster_blob::RasterError>> {
        if let Some((_, asset)) = envelope.vcs.genesis.facts().snapshot().assets.entry_at(self.asset) {
            self.asset += 1;
            return Some(match &asset.blob {
                Some(blob) if asset.valid_storage() => blob.checked().map(|reference| DrawingArchiveBlobStep::Root(reference.blob)),
                Some(_) => Err(semio_s_artifact_draw_drawing_model::raster_blob::RasterError::InvalidReference),
                None => Ok(DrawingArchiveBlobStep::Continue),
            });
        }
        if let Some(edit) = envelope.vcs.edits.get(self.edit) {
            if envelope.holds_committed_edit(&edit.id) {
                let item = if self.operation < edit.forwards.len() {
                    edit.forwards.get(self.operation)
                } else {
                    edit.inverse.get(self.operation - edit.forwards.len())
                };
                if let Some(operation) = item {
                    self.operation += 1;
                    return Some(operation.raster_blob_reference().map(|reference| reference
                        .map_or(DrawingArchiveBlobStep::Continue, DrawingArchiveBlobStep::Root)));
                }
            }
            self.edit += 1;
            self.operation = 0;
            return Some(Ok(DrawingArchiveBlobStep::Continue));
        }
        let conflict = envelope.conflicts.get(self.conflict)?;
        if let protocol::ConflictKind::Quarantined { envelopes } = &conflict.kind {
            if let Some(operation) = envelopes.get(self.quarantined) {
                self.quarantined += 1;
                return Some(Ok(DrawingArchiveBlobStep::Quarantined(operation)));
            }
        }
        self.conflict += 1;
        self.quarantined = 0;
        Some(Ok(DrawingArchiveBlobStep::Continue))
    }
}

impl DrawingMutation {""")
for p in [model.parent/"✏️editor/🖥️play-app/🦀️.rs",model.parent/"👁️viewer/🦀️.rs"]:
    hook = "    fn build_envelope_decode_owner_bundle()"
    edit(p,hook,'''    fn archive_blob_required() -> bool { true }

    fn archive_blob_visit(
        envelope: &store::os_store::store_schema::ArtifactEnvelopeOwners<Self::Snapshot, Self::Mutation>,
        positions: &mut [usize; 5],
    ) -> Result<semio_plugin::app::ArchiveBlobVisit, semio_framework_value::ValueError> {
        use semio_plugin::app::ArchiveBlobVisit;
        use semio_s_artifact_draw_drawing_mutations::{DrawingArchiveBlobCursor, DrawingArchiveBlobStep};
        let mut cursor = DrawingArchiveBlobCursor::from_positions(*positions);
        let step = cursor.step(envelope).transpose().map_err(|_| semio_framework_value::ValueError::literal(
            semio_framework_value::ValueRefusalKind::InvalidValue, "Draw archive raster reference",
        ))?;
        *positions = cursor.positions();
        Ok(match step {
            Some(DrawingArchiveBlobStep::Root(blob)) => ArchiveBlobVisit::Root { digest: blob.root, size: blob.size, pages: blob.pages },
            Some(DrawingArchiveBlobStep::Continue) => ArchiveBlobVisit::Pending,
            Some(DrawingArchiveBlobStep::Quarantined(_)) => ArchiveBlobVisit::Unsupported,
            None => ArchiveBlobVisit::Complete,
        })
    }

'''+hook)
asset=files[model/"🦀️.rs"][1]
lo=asset.rfind("#[derive(",0,asset.index("pub struct DrawingImageAsset"))
hi=asset.index("\n#[derive(", asset.index("pub struct DrawingImageAsset"))
(root:=ticket/"🗑️generated/performance-dec10").mkdir(parents=True,exist_ok=True)
(root/"drawing-image-asset.rs").write_text(asset[lo:hi])
data="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile=f"a/{p}",tofile=f"b/{p}")) for p,(a,b) in sorted(files.items()))
out=ticket/"drawing-asset-blob-model.DRAFT.patch"
out.write_text(data)
print(f"Staged {len(files)} source files and {c} inline asset constructors.")

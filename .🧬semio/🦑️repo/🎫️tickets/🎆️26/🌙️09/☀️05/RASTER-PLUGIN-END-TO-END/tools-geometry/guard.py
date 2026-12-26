import pathlib,difflib,sys,json,re
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(rel[-60:],a[:60],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
P='🧰️framework/🛍️products/💻️os/🔨️modules/'; C=P+'📡️spr/🧵️channel/'
edit(C+'📦️archive/🧬️schema/🦀️.rs',[('pub const DOCUMENT_ARCHIVE_VERSION: u8 = 1;\n','''pub const DOCUMENT_ARCHIVE_VERSION: u8 = 1;

thread_local! { static DOCUMENT_ARCHIVE_EXTENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// 📏️ Keeps the pack bytes of the archive this program last wrote or loaded, so an editor can refuse an edit that
/// would no longer be loadable.
pub fn record_document_archive_extent(bytes: usize) {
    DOCUMENT_ARCHIVE_EXTENT.with(|extent| extent.set(bytes));
}

/// 📏️ The pack bytes of the archive this program last wrote or loaded; `0` before either.
pub fn document_archive_extent() -> usize {
    DOCUMENT_ARCHIVE_EXTENT.with(std::cell::Cell::get)
}
''')])
edit(C+'🦀️.rs',[('DOCUMENT_ARCHIVE_MAXIMUM_BYTES,DOCUMENT_ARCHIVE_VERSION};','DOCUMENT_ARCHIVE_MAXIMUM_BYTES,DOCUMENT_ARCHIVE_VERSION,document_archive_extent,record_document_archive_extent};')])
spr=pathlib.Path(P+'📡️spr/🦀️.rs').read_text(encoding='utf-8')
line=[l for l in spr.split('\n') if 'DocumentArchivePack' in l and l.strip().startswith('AppDocumentIdentity')]
assert len(line)==1
edit(P+'📡️spr/🦀️.rs',[(line[0],line[0].replace('DocumentArchivePack,','DocumentArchivePack, document_archive_extent, record_document_archive_extent,',1))])
X=P+'🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs'
edit(X,[
 ('    let seq=*seq;\n    let admitted = with_instances_original_mut(runtime, |list| {\n        let mut instance = find_instance(list, instance_id)?;\n        let admitted = match parent {','''    let seq=*seq;
    let parent_bytes = parent.as_ref().map_or(archive.parent_pack.len() + archive.parent_spr.len(), |pages| pages.pack.len() + pages.spr.len());
    protocol::record_document_archive_extent(archive.members.iter().fold(parent_bytes, |total, member| total.saturating_add(member.envelope_pack.len())));
    let admitted = with_instances_original_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        let admitted = match parent {'''),
 ('        Ok(archive) => frames.push(protocol::AppFrame::DocumentArchive { in_reply_to: seq, archive }),','''        Ok(archive) => {
            protocol::record_document_archive_extent(archive.members.iter().fold(archive.parent_pack.len() + archive.parent_spr.len(), |total, member| total.saturating_add(member.envelope_pack.len())));
            frames.push(protocol::AppFrame::DocumentArchive { in_reply_to: seq, archive })
        }''')])
D='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/'
I=D+'✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/'
edit(I+'🦀️.rs',[('/// 🧮️ The bytes `raw` pixel bytes take as base64','''/// 🈵️ The code of the refusal of a new image in a document that could no longer be loaded with it.
pub const DOCUMENT_FULL_CODE: &str = "raster.document.full";
/// ⚖️ Archive bytes one byte of new pixels costs, in tenths: the image in the snapshot and again in the history.
pub const ARCHIVE_TENTHS_PER_RAW_BYTE: usize = 26;

/// 🈵️ Refuses `raw` new pixel bytes when an archive of `extent` bytes would reach the loadable maximum with them.
pub fn admit_archive(extent: usize, raw: usize, locale: &str) -> Result<(), Fault> {
    let growth = raw.saturating_mul(ARCHIVE_TENTHS_PER_RAW_BYTE) / 10;
    if raw == 0 || extent.saturating_add(growth) < semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES {
        return Ok(());
    }
    let message = if locale.starts_with("de") { "Dieses Dokument ist voll. Exportieren oder ein neues Dokument beginnen." } else { "This document is full. Export it or start a new one." };
    Err(Fault::new(FaultOrigin::App, DOCUMENT_FULL_CODE, message.to_string()))
}

/// 🧮️ The bytes `raw` pixel bytes take as base64'''),
 ('    let german = locale.starts_with("de");\n    let stored = stored_bytes(raw);','    admit_archive(semio_os_spr::document_archive_extent(), raw, locale)?;\n    let german = locale.starts_with("de");\n    let stored = stored_bytes(raw);')])
edit(I+'🧪️tests/🦀️.rs',[('#[test]\nfn every_entry_way_follows_the_shared_limits() {','''#[test]
fn a_full_document_takes_no_new_image() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("full.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        for locale in ["en", "de"] {
            let admission = admit_archive(row["extent"].as_u64().unwrap() as usize, row["raw"].as_u64().unwrap() as usize, locale);
            assert_eq!(admission.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
            if let Err(fault) = admission {
                assert_eq!(fault.code.0, DOCUMENT_FULL_CODE, "{row}");
            }
        }
    }
}

#[test]
fn every_entry_way_follows_the_shared_limits() {''')])
MAX=134217728
rows=[{"extent":0,"raw":16777216,"admitted":True},{"extent":MAX-2600,"raw":999,"admitted":True},{"extent":MAX-2600,"raw":1000,"admitted":False},{"extent":MAX,"raw":1,"admitted":False},{"extent":MAX,"raw":0,"admitted":True},{"extent":90000000,"raw":16777216,"admitted":True},{"extent":100000000,"raw":16777216,"admitted":False}]
for r in rows: assert r["admitted"]==(r["raw"]==0 or r["extent"]+r["raw"]*26//10<MAX),r
done[I+'🧪️tests/full.json']=('',json.dumps({"maximumBytes":MAX,"tenthsPerRawByte":26,"cases":rows})+'\n')
done[I+'🧪️tests/full.test.ts']=('','''/** 🧪️ Checks the shared full-document vectors with exact integer arithmetic. */
import { expect, test } from "bun:test";
import fixture from "./full.json";

test("🈵️ a new image is admitted only while the archive stays loadable with it", () => {
  for (const row of fixture.cases) {
    const growth = Number((BigInt(row.raw) * BigInt(fixture.tenthsPerRawByte)) / 10n);
    expect([row.extent, row.raw, row.raw === 0 || row.extent + growth < fixture.maximumBytes]).toEqual([row.extent, row.raw, row.admitted]);
  }
});
''')
N=D+'🧬️schema/📢️fault-notices/🦀️.rs'
t=pathlib.Path(N).read_text(encoding='utf-8'); l=[x for x in t.split('\n') if '("raster.selection.none"' in x][0]
indent=l[:len(l)-len(l.lstrip())]
edit(N,[(l,l+'\n'+indent+'("raster.document.full", LocalizedLabel::native("This document is full. Export it or start a new one.", "Dieses Dokument ist voll. Exportieren oder ein neues Dokument beginnen.")),')])
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),('a/'+rel) if o else '/dev/null','b/'+rel))
(pathlib.Path(sys.argv[1])/'document-full-guard-on-l2n.patch').write_text(diff,encoding='utf-8'); print(len(done),'files')

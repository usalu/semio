import pathlib,difflib,sys,json,os
os.chdir(os.path.expanduser('~/semio-raster-l2p'))
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=done.get(rel,(None,))[0] if rel in done else f.read_text(encoding='utf-8'); new=done[rel][1] if rel in done else old
    for a,b,*n in pairs:
        c=n[0] if n else 1
        assert new.count(a)==c,(rel[-60:],a[:70],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
T='🧰️framework/🔨️modules/⏱️trace/'
M=T+'🧮️memory/🦀️.rs'
edit(M,[('    static GRANTED_BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(GUEST_LINEAR_MEMORY_MAXIMUM_BYTES) };','    static GRANTED_BYTES: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };'),
 ('        GRANTED_BYTES.set(usize::try_from(bytes).unwrap_or(usize::MAX));','        GRANTED_BYTES.set(Some(usize::try_from(bytes).unwrap_or(usize::MAX)));'),
 ('pub fn guest_linear_memory_grant_bytes() -> usize {\n    GRANTED_BYTES.get()\n}','pub fn guest_linear_memory_grant_bytes() -> usize {\n    GRANTED_BYTES.get().unwrap_or(GUEST_LINEAR_MEMORY_MAXIMUM_BYTES)\n}\n\n/// 🎫️ The grant the host actually told this guest; `None` until it did, and then a limit that protects a small device applies.\npub fn guest_linear_memory_known_grant_bytes() -> Option<usize> {\n    GRANTED_BYTES.get()\n}')])
edit(T+'🦀️.rs',[('guest_linear_memory_grant_bytes, ','guest_linear_memory_grant_bytes, guest_linear_memory_known_grant_bytes, ')])
D='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs'
edit(D,[('                let instance = request.instance_id;\n                if actor.is_empty()','                let instance = request.instance_id;\n                semio_framework_trace::grant_guest_linear_memory(quotas.memory_bytes);\n                if actor.is_empty()')])
H='🌎️hub/🧩️compositions/🖨️raster/'
edit(H+'🦀️.rs',[('        .execution(ExecutionMode::Isolated)\n','        .execution(ExecutionMode::Isolated)\n        .quota(semio_plugin::kernel::QuotaSchema { memory_bytes: Some(1 << 30), ..Default::default() })\n')])
J=H+'🧩️component/🔣️.json'
edit(J,[('"quotas": {}','"quotas": {"memoryBytes": 1073741824}')])
R='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/'
B=R+'✏️editor/🎞️reserved-import/🪜️base64/'
res=[l for l in pathlib.Path(B+'📦️packages/🦀️rust/Cargo.toml').read_text(encoding='utf-8').split('\n') if l.startswith('semio-framework-pixels-resample')][0]
edit(B+'📦️packages/🦀️rust/Cargo.toml',[(res,res+'\n'+res.replace('semio-framework-pixels-resample','semio-framework-trace').replace('🔲️pixels/🔁️resample','⏱️trace'))])
I=B+'📏️image-storage/'
edit(I+'🦀️.rs',[
 ('/// 🚫️ The code of every refusal of an image a document cannot take.','''/// 📱️ The grant assumed for a guest that was told none: the smallest any device gets.
pub const UNKNOWN_GRANT_BYTES: usize = 536_870_912;
/// ⚖️ Guest memory needed for each byte of archive a document may load from.
pub const GRANT_BYTES_PER_ARCHIVE_BYTE: usize = 8;

/// 🗃️ Largest archive a document may reach on a device that grants `granted` bytes of guest memory.
pub fn loadable_archive_bytes_for(granted: Option<usize>) -> usize {
    semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES.min(granted.unwrap_or(UNKNOWN_GRANT_BYTES) / GRANT_BYTES_PER_ARCHIVE_BYTE)
}

/// 🗃️ [`loadable_archive_bytes_for`] this guest.
pub fn loadable_archive_bytes() -> usize {
    loadable_archive_bytes_for(semio_framework_trace::guest_linear_memory_known_grant_bytes())
}

/// 🗄️ [`IMAGE_BYTES_BUDGET`] as this device allows it: three eighths of its loadable archive.
pub fn image_bytes_budget() -> usize {
    loadable_archive_bytes() / 8 * 3
}

/// 📱️ Whether this device allows less than the format does.
fn small_device() -> bool {
    loadable_archive_bytes() < semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES
}

/// 🚫️ The code of every refusal of an image a document cannot take.'''),
 ('pub const IMAGE_TOO_LARGE_CODE: &str = "raster.image.too-large";\n','pub const IMAGE_TOO_LARGE_CODE: &str = "raster.image.too-large";\n/// 📱️ The same refusal where the device allows less, so that its notice states that device\'s numbers.\npub const IMAGE_TOO_LARGE_SMALL_DEVICE_CODE: &str = "raster.image.too-large-small-device";\n'),
 ('extent.saturating_add(growth) < semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES {','extent.saturating_add(growth) < loadable_archive_bytes() {'),
 ('    let after = kept.saturating_add(stored);\n    if after > IMAGE_BYTES_BUDGET && after > held','    let after = kept.saturating_add(stored);\n    let budget = image_bytes_budget();\n    if after > budget && after > held'),
 ('        let free = IMAGE_BYTES_BUDGET.saturating_sub(kept);','        let free = budget.saturating_sub(kept);'),
 ('{IMAGE_BYTES_BUDGET} Bytes, frei','{budget} Bytes, frei'),('{IMAGE_BYTES_BUDGET} bytes, {free}','{budget} bytes, {free}'),
 ('        return Err(Fault::new(FaultOrigin::App, IMAGE_TOO_LARGE_CODE, message));','        return Err(Fault::new(FaultOrigin::App, if small_device() { IMAGE_TOO_LARGE_SMALL_DEVICE_CODE } else { IMAGE_TOO_LARGE_CODE }, message));')])
s=done[I+'🦀️.rs'][1]
F=R+'✏️editor/🎞️reserved-import/📂️file/🦀️.rs'
edit(F,[('"raster.import.image-too-large").into());','if base64_ingress::image_storage::loadable_archive_bytes() < semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES { "raster.import.image-too-large-small-device" } else { "raster.import.image-too-large" }).into());')]) if 'semio-os-spr' in pathlib.Path(R+'✏️editor/📦️packages/🦀️rust/Cargo.toml').read_text(encoding='utf-8') else edit(F,[('"raster.import.image-too-large").into());','base64_ingress::image_storage::import_too_large_code()).into());')])
if F in done and 'import_too_large_code' in done[F][1]:
    edit(I+'🦀️.rs',[('/// 🚫️ The code of every refusal of an image a document cannot take.','/// 📱️ The refusal code of a JSON document whose images do not fit this device.\npub fn import_too_large_code() -> &\'static str {\n    if small_device() { "raster.import.image-too-large-small-device" } else { "raster.import.image-too-large" }\n}\n\n/// 🚫️ The code of every refusal of an image a document cannot take.')])
N=R+'🧬️schema/📢️fault-notices/🦀️.rs'
text=pathlib.Path(N).read_text(encoding='utf-8')
extra=[]
for code,pairs in (("raster.image.too-large",[("50,331,648","25,165,824"),("9.4 million","4.7 million"),("50.331.648","25.165.824"),("9,4 Millionen","4,7 Millionen")]),("raster.import.image-too-large",[("50,331,648 bytes (48 MiB)","25,165,824 bytes (24 MiB)"),("50.331.648 Bytes (48 MiB)","25.165.824 Bytes (24 MiB)")])):
    line=[l for l in text.split('\n') if '("%s",'%code in l]; assert len(line)==1
    small=line[0].replace('("%s",'%code,'("%s-small-device",'%code)
    for a,b in pairs:
        assert a in small,(code,a); small=small.replace(a,b)
    extra.append((line[0],line[0]+'\n'+small))
edit(N,extra)
# laws
rows=[{"granted":None,"archive":67108864,"budget":25165824},{"granted":536870912,"archive":67108864,"budget":25165824},{"granted":1073741824,"archive":134217728,"budget":50331648},{"granted":2147483648,"archive":134217728,"budget":50331648}]
photo=16777216
stored=(photo+2)//3*4
assert stored<=25165824 and 2*stored>25165824 and 2*stored<=50331648
done[I+'🧪️tests/grants.json']=('',json.dumps({"bytesPerArchiveByte":8,"unknownGrant":536870912,"formatMaximum":134217728,"photoRawBytes":photo,"cases":rows})+'\n')
done[I+'🧪️tests/grants.test.ts']=('','''/** 📱️ Checks the shared grant vectors and the small device's notices with exact arithmetic and Node's base64. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import law from "./grants.json";

test("📱️ the limits follow the granted memory", () => {
  for (const row of law.cases) {
    const archive = Math.min(law.formatMaximum, (row.granted ?? law.unknownGrant) / law.bytesPerArchiveByte);
    expect([archive, (archive / 8) * 3]).toEqual([row.archive, row.budget]);
  }
  const stored = Buffer.alloc(law.photoRawBytes).toString("base64").length, small = law.cases[0]!.budget;
  expect([stored <= small, 2 * stored <= small]).toEqual([true, false]);
  const table = readFileSync(resolve(import.meta.dir, "../../../../../../🧬️schema/📢️fault-notices/🦀️.rs"), "utf8");
  for (const code of ["raster.image.too-large-small-device", "raster.import.image-too-large-small-device"]) {
    const [, en, de] = new RegExp(`\\\\("${code}", LocalizedLabel::native\\\\("([^"]*)", "([^"]*)"\\\\)\\\\)`, "u").exec(table)!;
    expect(en).toContain(new Intl.NumberFormat("en-US").format(small));
    expect(de).toContain(new Intl.NumberFormat("de-DE").format(small));
  }
});
''')
t=done.get(I+'🧪️tests/🦀️.rs')
edit(I+'🧪️tests/🦀️.rs',[
 ('#[test]\nfn a_full_document_takes_no_new_image() {','''#[test]
fn the_limits_follow_the_granted_memory() {
    let law: serde_json::Value = serde_json::from_str(include_str!("grants.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let archive = loadable_archive_bytes_for(row["granted"].as_u64().map(|bytes| bytes as usize));
        assert_eq!((archive, archive / 8 * 3), (row["archive"].as_u64().unwrap() as usize, row["budget"].as_u64().unwrap() as usize), "{row}");
    }
    let raw = law["photoRawBytes"].as_u64().unwrap() as usize;
    assert!(admit_exchange(0, 0, raw, 2048, 2048, "en").is_ok(), "a guest told nothing still takes one photo");
    let Err(refusal) = admit_exchange(stored_bytes(raw), 0, raw, 2048, 2048, "de") else { panic!("the second photo is refused") };
    assert_eq!(refusal.code.0, IMAGE_TOO_LARGE_SMALL_DEVICE_CODE);
}

#[test]
fn a_full_document_takes_no_new_image() {
    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));''')]+[(a,a+'\n    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));') for a in ('fn every_entry_way_follows_the_shared_limits() {','fn images_admitted_between_two_saves_add_up() {')]+[('fn assert_resize_rows(twin: bool) {','fn assert_resize_rows(twin: bool) {\n    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));')])
diff=''
for rel,(o,n) in done.items():
    p=pathlib.Path(rel); p.write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),('a/'+rel) if o else '/dev/null','b/'+rel))
(pathlib.Path(sys.argv[1])/'memory-follows-device-on-l2n-0507.patch').write_text(diff,encoding='utf-8'); print(len(done),'files')

import pathlib,difflib,sys,json,hashlib,re
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b,*n in pairs:
        c=n[0] if n else 1
        assert new.count(a)==c,(rel[-50:],a[:60],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
P='🧰️framework/🛍️products/💻️os/🔨️modules/'; C=P+'📡️spr/🧵️channel/'
edit(C+'📦️archive/🧬️schema/🦀️.rs',[
 ('thread_local! { static DOCUMENT_ARCHIVE_EXTENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }','thread_local! { static DOCUMENT_ARCHIVE_EXTENT: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) }; }'),
 ('    DOCUMENT_ARCHIVE_EXTENT.with(|extent| extent.set(bytes));\n}','    DOCUMENT_ARCHIVE_EXTENT.with(|extent| extent.set((bytes, 0)));\n}\n\n/// 📈️ Adds what an admitted edit will put into the archive until its next length is recorded.\npub fn grow_document_archive_extent(bytes: usize) {\n    DOCUMENT_ARCHIVE_EXTENT.with(|extent| {\n        let (saved, pending) = extent.get();\n        extent.set((saved, pending.saturating_add(bytes)));\n    });\n}'),
 ('/// 📏️ The pack bytes of the archive this program last wrote or loaded; `0` before either.','/// 📏️ The pack bytes of the archive this program last wrote or loaded, plus what edits admitted since will add.'),
 ('    DOCUMENT_ARCHIVE_EXTENT.with(std::cell::Cell::get)\n','    DOCUMENT_ARCHIVE_EXTENT.with(|extent| extent.get().0.saturating_add(extent.get().1))\n')])
for f in (C+'🦀️.rs',P+'📡️spr/🦀️.rs'):
    t=pathlib.Path(f).read_text(encoding='utf-8'); assert t.count('record_document_archive_extent')==1
    edit(f,[('record_document_archive_extent','record_document_archive_extent, grow_document_archive_extent')])
I='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/'
s=pathlib.Path(I+'🦀️.rs').read_text(encoding='utf-8')
def body(name):
    a=s.index('pub fn %s('%name); b=s.index('\n}\n',a)+3; return s[a:b]
nm,mu,rz,enc=body('admit_new_image'),body('admit_mutations'),body('admit_resize'),body('admit_encoded_extent')
call='admit_exchange(held_bytes(snapshot), 0, (width as usize).saturating_mul(height as usize).saturating_mul(4), width, height, locale)'
assert nm.count(call)==1
nm2=nm.replace('    '+call+'\n','    let raw = (width as usize).saturating_mul(height as usize).saturating_mul(4);\n    admit_exchange(held_bytes(snapshot), 0, raw, width, height, locale).inspect(|_| note_new_pixels(raw))\n')
c2='admit_exchange(held_bytes(snapshot), released, raw, largest.0, largest.1, locale)'; assert mu.count(c2)==1
mu2=mu.replace(c2,c2+'.inspect(|_| note_new_pixels(raw))')
c3='admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| ())'; assert rz.count(c3)==1
rz2=rz.replace(c3,'admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| note_new_pixels(raw))')
c4='admit_new_image(snapshot, width, height, locale).map(|_| ())'; assert enc.count(c4)==1
enc2=enc.replace(c4,'admit_exchange(held_bytes(snapshot), 0, (width as usize).saturating_mul(height as usize).saturating_mul(4), width, height, locale).map(|_| ())')
edit(I+'🦀️.rs',[(nm,nm2),(mu,mu2),(rz,rz2),(enc,enc2),('/// 🧮️ The bytes `raw` pixel bytes take as base64','/// 📈️ Counts an admitted image until the next saved length arrives, so edits between two saves add up.\npub fn note_new_pixels(raw: usize) {\n    semio_os_spr::grow_document_archive_extent(raw.saturating_mul(ARCHIVE_TENTHS_PER_RAW_BYTE) / 10);\n}\n\n/// 🧮️ The bytes `raw` pixel bytes take as base64')])
F=I+'🧪️tests/full.json'; o=pathlib.Path(F).read_text(encoding='utf-8'); d=json.loads(o)
d["sequence"]={"saved":90000000,"raw":16777216,"admitted":[True,False,False],"savedAgain":1000,"afterSave":True}
assert 90000000+16777216*26//10<134217728 and 90000000+2*(16777216*26//10)>=134217728
done[F]=(o,json.dumps(d)+'\n')
edit(I+'🧪️tests/🦀️.rs',[('#[test]\nfn the_extent_is_read_from_the_start_of_the_base64_text() {','''#[test]
fn images_admitted_between_two_saves_add_up() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("full.json")).unwrap();
    let row = &fixture["sequence"];
    let raw = row["raw"].as_u64().unwrap() as usize;
    semio_os_spr::record_document_archive_extent(row["saved"].as_u64().unwrap() as usize);
    for expected in row["admitted"].as_array().unwrap() {
        let admitted = admit_archive(semio_os_spr::document_archive_extent(), raw, "en").is_ok();
        assert_eq!(Some(admitted), expected.as_bool(), "{row}");
        if admitted {
            note_new_pixels(raw);
        }
    }
    semio_os_spr::record_document_archive_extent(row["savedAgain"].as_u64().unwrap() as usize);
    assert_eq!(Some(admit_archive(semio_os_spr::document_archive_extent(), raw, "en").is_ok()), row["afterSave"].as_bool(), "{row}");
    semio_os_spr::record_document_archive_extent(0);
}

#[test]
fn the_extent_is_read_from_the_start_of_the_base64_text() {''')])
G='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json'
g=pathlib.Path(G).read_text(encoding='utf-8')
m=re.search(r'\n( *)\{"crate": "semio_hub_flow_component", "target": "wasm32-wasip2"',g); assert m
edit(G,[(m.group(0),'\n'+m.group(1)+'{"crate": "semio_hub_raster_component", "target": "wasm32-wasip2", "measuredMegabytes": 3831, "budgetMegabytes": 4608, "action": "serial-backend"},'+m.group(0))])
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
json.loads(pathlib.Path(G).read_text(encoding='utf-8'))
t=pathlib.Path(sys.argv[1]); p=t/'pending-growth-and-link-4608-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"site/release/link-grant-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')

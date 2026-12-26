import pathlib,difflib,sys,json,hashlib
I='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(a[:70],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
edit(I+'🦀️.rs',[('    admit_archive(semio_os_spr::document_archive_extent(), raw, locale)?;','    admit_archive(semio_os_spr::document_archive_extent(), rewritten_pixels(raw, released), locale)?;'),
 ('.inspect(|_| note_new_pixels(raw))\n}\n\n','.inspect(|_| note_new_pixels(raw))\n}\n\n') if False else ('/// 📈️ Counts an admitted image','''/// 🔁️ Raw pixel bytes an edit writes into the history: the new image, and the replaced ones its inverse keeps (`released`
/// counts their stored bytes).
pub const fn rewritten_pixels(raw: usize, released: usize) -> usize {
    if raw == 0 {
        0
    } else {
        raw.saturating_add(released / 4 * 3)
    }
}

/// 📈️ Counts an admitted image'''),
 ('.inspect(|_| note_new_pixels(raw))','.inspect(|_| note_new_pixels(rewritten_pixels(raw, released)))') ] if False else [])
s=pathlib.Path(I+'🦀️.rs').read_text(encoding='utf-8')
new=s
for a,b in [('    admit_archive(semio_os_spr::document_archive_extent(), raw, locale)?;','    admit_archive(semio_os_spr::document_archive_extent(), rewritten_pixels(raw, released), locale)?;'),
 ('/// 📈️ Counts an admitted image','/// 🔁️ Raw pixel bytes an edit writes into the history: the new image, and the replaced ones its inverse keeps (`released`\n/// counts their stored bytes).\npub const fn rewritten_pixels(raw: usize, released: usize) -> usize {\n    if raw == 0 {\n        0\n    } else {\n        raw.saturating_add(released / 4 * 3)\n    }\n}\n\n/// 📈️ Counts an admitted image'),
 ('admit_exchange(held_bytes(snapshot), released, raw, largest.0, largest.1, locale).inspect(|_| note_new_pixels(raw))','admit_exchange(held_bytes(snapshot), released, raw, largest.0, largest.1, locale).inspect(|_| note_new_pixels(rewritten_pixels(raw, released)))'),
 ('admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| note_new_pixels(raw))','admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| note_new_pixels(rewritten_pixels(raw, replaced)))')]:
    assert new.count(a)==1,(a[:70],new.count(a)); new=new.replace(a,b)
done={I+'🦀️.rs':(s,new)}
edit(I+'🧪️tests/🦀️.rs',[('#[test]\nfn images_admitted_between_two_saves_add_up() {','#[test]\nfn an_edit_that_replaces_images_counts_the_old_pixels_too() {\n    let fixture: serde_json::Value = serde_json::from_str(include_str!("full.json")).unwrap();\n    for row in fixture["rewritten"].as_array().unwrap() {\n        let number = |key: &str| row[key].as_u64().unwrap() as usize;\n        assert_eq!(rewritten_pixels(number("raw"), stored_bytes(number("replacedRaw"))), number("counted"), "{row}");\n    }\n}\n\n#[test]\nfn images_admitted_between_two_saves_add_up() {')])
F=I+'🧪️tests/full.json'; o=pathlib.Path(F).read_text(encoding='utf-8'); d=json.loads(o)
st=lambda r:(r+2)//3*4
d["rewritten"]=[{"raw":raw,"replacedRaw":old,"counted":0 if raw==0 else raw+st(old)//4*3} for raw,old in ((16777216,0),(16777216,16777216),(1960000,19600),(0,16777216))]
done[F]=(o,json.dumps(d)+'\n')
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
t=pathlib.Path(sys.argv[1]); p=t/'guard-counts-replaced-pixels-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"save-without-text-log-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')

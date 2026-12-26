import pathlib,difflib,sys,json,hashlib,base64,struct
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(a[:60],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
R='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/'
I=R+'🪜️base64/📏️image-storage/'
edit(I+'🦀️.rs',[('''pub fn admit_header(snapshot: &RasterSnapshot, bytes: &[u8], locale: &str) -> Result<(), Fault> {
    let Some((width, height)) = header_extent(bytes) else { return Ok(()) };
''','''pub fn admit_header(snapshot: &RasterSnapshot, bytes: &[u8], locale: &str) -> Result<(), Fault> {
    let Some((width, height)) = header_extent(bytes) else { return Ok(()) };
    admit_encoded_extent(snapshot, width, height, locale)
}

/// ⏱️ Base64 characters read ahead of decoding a file, enough for the header of every format that states its size first.
pub const HEADER_PREFIX_CHARACTERS: usize = 87_376;

/// ⏱️ The extent stated at the start of a base64 file, read before the file is decoded; `None` when the start does not say.
pub fn prefix_extent(text: &str) -> Option<(u32, u32)> {
    let length = text.len().min(HEADER_PREFIX_CHARACTERS) / 4 * 4;
    header_extent(&semio_framework_io_base64::base64_standard_decode(text.as_bytes().get(..length)?).ok()?)
}

/// 🚦️ Judges an encoded `width × height` image by the extent it keeps after import.
pub fn admit_encoded_extent(snapshot: &RasterSnapshot, width: u32, height: u32, locale: &str) -> Result<(), Fault> {
''')])
F=R+'📂️file/🦀️.rs'
edit(F,[('    json: bool,\n}\n','    json: bool,\n    extent: Option<(u32, u32)>,\n}\n'),
 ('        self.import.ingress.begin_at(&mut file.payload, offset, cx)','        if !self.json {\n            self.extent = self.extent.or_else(|| file.payload.get(offset..).and_then(base64_ingress::image_storage::prefix_extent));\n        }\n        self.import.ingress.begin_at(&mut file.payload, offset, cx)'),
 ('            return self.step_json(input, cx);\n        }\n','            return self.step_json(input, cx);\n        }\n        if let Some((width, height)) = self.extent.take() {\n            let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());\n            base64_ingress::image_storage::admit_encoded_extent(input.snapshot, width, height, locale)?;\n        }\n')])
hdr=json.loads(pathlib.Path(I+'🧪️tests/header-extent.json').read_text(encoding='utf-8'))
edit(I+'🧪️tests/🦀️.rs',[('#[test]\nfn a_full_document_takes_no_new_image() {','''#[test]
fn the_extent_is_read_from_the_start_of_the_base64_text() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("header-extent.json")).unwrap();
    for row in fixture["headers"].as_array().unwrap().iter().filter(|row| row["decodable"].as_bool() == Some(true)) {
        let text = row["base64"].as_str().unwrap();
        let whole = header_extent(&semio_framework_io_base64::base64_standard_decode(text.as_bytes()).unwrap());
        assert_eq!(prefix_extent(text), whole, "{row}");
        assert_eq!(prefix_extent(&format!("{text}{}", "A".repeat(2 * HEADER_PREFIX_CHARACTERS))).is_some(), whole.is_some() && !text.ends_with('='), "{row}");
    }
}

#[test]
fn a_full_document_takes_no_new_image() {''')])
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
t=pathlib.Path(sys.argv[1]); p=t/'refuse-from-header-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"job-spend-printed-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')

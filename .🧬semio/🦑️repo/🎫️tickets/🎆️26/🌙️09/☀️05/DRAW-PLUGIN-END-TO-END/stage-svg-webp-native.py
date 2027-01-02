from pathlib import Path
import base64, difflib, json
root = Path("✏️s/🔌️plugins/🖍️draw")
source = next(p for p in root.rglob("📄️document/🦀️.rs") if "svg" in str(p) and "import" in str(p))
test = next(p for p in root.rglob("📄️document/🧪️tests/🔬️unit/🦀️.rs") if "svg" in str(p))
original = source.read_text()
updated = original.replace("use semio_s_artifact_draw_drawing_model::picture_pixels::AdmissionJob;", "use semio_s_artifact_draw_drawing_model::picture_pixels::{AdmissionJob,WebpPictureValidation};")
updated = updated.replace("admitting:Option<(String,AdmissionJob)>,admitted:", "admitting:Option<(String,AdmissionJob)>,verifying:Option<(String,WebpPictureValidation)>,admitted:")
updated = updated.replace('data.starts_with("data:image/jpeg;base64,")).collect', 'data.starts_with("data:image/jpeg;base64,")||data.starts_with("data:image/webp;base64,")).collect')
updated = updated.replace("self.queue.len()+usize::from(self.reading.is_some())+usize::from(self.admitting.is_some())", "self.queue.len()+usize::from(self.reading.is_some())+usize::from(self.admitting.is_some())+usize::from(self.verifying.is_some())")
updated = updated.replace("        if let Some((data,mut job))=self.admitting.take() {", """        if let Some((data,mut job))=self.verifying.take() {
            return Some(match job.advance() {
                Ok(None)=>{self.verifying=Some((data,job));false}
                Ok(Some(asset))=>{self.admitted.insert(data,asset);true}
                Err(_)=>true
            });
        }
        if let Some((data,mut job))=self.admitting.take() {""")
updated = updated.replace("                Ok(Some(asset))=>{self.admitted.insert(data,asset);true}", """                Ok(Some(asset))=>{
                    if data.starts_with("data:image/webp;base64,") {
                        if !asset.media_type.eq_str("image/webp") {return Some(true);}
                        match WebpPictureValidation::new(asset) {Ok(job)=>{self.verifying=Some((data,job));false}Err(_)=>true}
                    } else {self.admitted.insert(data,asset);true}
                }""", 1 if False else 0)
# Replace the admission arm only; the verification arm publishes directly.
old = """        if let Some((data,mut job))=self.admitting.take() {
            return Some(match job.advance() {
                Ok(None)=>{self.admitting=Some((data,job));false}
                Ok(Some(asset))=>{self.admitted.insert(data,asset);true}
                Err(_)=>true
            });
        }"""
new = """        if let Some((data,mut job))=self.admitting.take() {
            return Some(match job.advance() {
                Ok(None)=>{self.admitting=Some((data,job));false}
                Ok(Some(asset))=>{
                    if data.starts_with("data:image/webp;base64,") {
                        if !asset.media_type.eq_str("image/webp") {return Some(true);}
                        match WebpPictureValidation::new(asset) {Ok(job)=>{self.verifying=Some((data,job));false}Err(_)=>true}
                    } else {self.admitted.insert(data,asset);true}
                }
                Err(_)=>true
            });
        }"""
assert old in updated
updated = updated.replace(old,new)
assert updated != original
fixture = json.loads(Path("🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🧪️tests/🧫️fixtures/🔣️.json").read_text())
row=next(row for row in fixture["cases"] if row["name"]=="lossless-maximum-color-cache")
encoded=row["base64"]
broken=base64.b64encode(Path(__file__).with_name("webp-entropy-truncated.webp").read_bytes()).decode()
extra = f'''
#[test]
fn embedded_webp_is_verified_before_svg_image_publication() {{
    let source=format!(r#"<svg width=\"10\" height=\"10\"><image width=\"10\" height=\"10\" href=\"data:image/webp;base64,{{}}\"/></svg>"#, "{encoded}");
    let mut job=super::SvgImportJob::new(&source,"webp").unwrap();
    let mut turns=0;
    while !job.step(1).unwrap().done {{turns+=1;assert!(turns<100_000);}}
    assert!(turns>2);
    let document=job.take().unwrap();
    assert_eq!(document.assets.len(),1);
    let asset=document.assets.values().next().unwrap();
    assert!(asset.media_type.eq_str("image/webp"));
    assert_eq!((asset.width,asset.height),(1,1));
    assert_eq!(asset.bytes(),base64_codec::base64_standard_decode("{encoded}").unwrap());
}}

#[test]
fn embedded_webp_bad_entropy_is_dropped_and_cancel_does_not_publish() {{
    let source=format!(r#"<svg width=\"10\" height=\"10\"><image width=\"10\" height=\"10\" href=\"data:image/webp;base64,{{}}\"/></svg>"#, "{broken}");
    let mut job=super::SvgImportJob::new(&source,"webp").unwrap();
    let mut turns=0;
    while !job.step(1).unwrap().done {{turns+=1;assert!(turns<100_000);}}
    assert!(job.dropped().iter().any(|(kind,count)|kind.key()=="image"&&*count>0));
    assert!(job.take().unwrap().assets.is_empty());
    let mut job=super::SvgImportJob::new(&source,"webp").unwrap();
    job.step(1).unwrap();job.cancel();
    assert!(job.step(1).is_err());assert!(job.take().is_err());
}}
'''
patch = "".join(difflib.unified_diff(original.splitlines(True),updated.splitlines(True),fromfile="a/"+str(source),tofile="b/"+str(source)))
oldtest=test.read_text()
patch += "".join(difflib.unified_diff(oldtest.splitlines(True),(oldtest+extra).splitlines(True),fromfile="a/"+str(test),tofile="b/"+str(test)))
out=Path(__file__).with_name("svg-webp-native-staged.patch")
out.write_text(patch)
print(out)

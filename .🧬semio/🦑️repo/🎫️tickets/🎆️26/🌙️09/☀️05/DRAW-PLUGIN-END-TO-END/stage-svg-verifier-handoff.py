from pathlib import Path
import difflib
stage=Path(__file__).parent/"🗑️generated/webp-model-fresh/tree"
p=next(stage.rglob("🖼️picture-pixels/🦀️.rs"))
s=p.read_text()
needle="""    /// ⏭️ Performs a limited run and recovers the exact encoded asset on completion.
    pub fn advance(&mut self) -> Result<Option<DrawingImageAsset>, PictureFault> {"""
replacement="""    /// 📦️ Transfers the live verifier to a host-controlled retirement owner.
    pub fn into_verifier(self) -> WebpPictureVerifier { self.verifier }

    /// ⏭️ Performs a limited run and recovers the exact encoded asset on completion.
    pub fn advance(&mut self) -> Result<Option<DrawingImageAsset>, PictureFault> {"""
assert needle in s
s2=s.replace(needle,replacement)
name=str(p.relative_to(stage))
patch="".join(difflib.unified_diff(s.splitlines(True),s2.splitlines(True),fromfile="a/"+name,tofile="b/"+name))
t=next(stage.rglob("🖼️picture-pixels/🧪️tests/🦀️.rs"))
tests=t.read_text()
extra="""
#[test]
fn partial_webp_validation_handoff_keeps_the_verified_original() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🧪️tests/🧫️fixtures/validation.json")).unwrap();
    let row=fixture["cases"].as_array().unwrap().iter().find(|row|row["readable"].as_bool()==Some(true)).unwrap();
    let mut admission=AdmissionJob::new(bytes(row)).unwrap();
    let asset=(0..32).find_map(|_|admission.advance().unwrap()).unwrap();
    let mut validation=WebpPictureValidation::new(asset.clone()).unwrap();
    assert!(validation.advance().unwrap().is_none());
    let mut verifier=validation.into_verifier();
    let stock=RetainedCloneGrant {maximum_items:32_000_000,maximum_copy_bytes:1<<31,maximum_capacity_bytes:1<<29,maximum_release_bytes:1<<29,maximum_depth:64};
    let mut wallet=semio_framework_value::AuthoringWallet::new(stock,1<<33);
    for _ in 0..1_000_000 {
        let (demand,work)=verifier.demands().unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_depth:demand.depth,..Default::default()};
        let turn=wallet.run(grant,work,|effect|verifier.advance(effect)).unwrap().unwrap();
        let (result,receipt)=turn.output.unwrap();wallet.post(receipt).unwrap();
        if let Some(result)=result {assert_eq!(result,asset);return;}
    }
    panic!("verification handoff stalled");
}
"""
tname=str(t.relative_to(stage))
patch += "".join(difflib.unified_diff(tests.splitlines(True),(tests+extra).splitlines(True),fromfile="a/"+tname,tofile="b/"+tname))
Path(__file__).with_name("svg-verifier-handoff-staged.patch").write_text(patch)
print("staged handoff patch generated")

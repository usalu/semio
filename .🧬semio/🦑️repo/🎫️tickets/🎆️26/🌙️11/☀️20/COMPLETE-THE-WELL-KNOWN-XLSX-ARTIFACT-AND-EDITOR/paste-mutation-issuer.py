from pathlib import Path
import hashlib,json,subprocess,sys
ticket=Path(sys.argv[1]); generated=ticket/"🗑️generated"
source=generated/"master-canonical-emission"; dest=generated/"paste-mutation"
dest.mkdir(exist_ok=True)
original=(source/"emission.rs").read_text()
def replace_once(text,before,after):
    assert text.count(before)==1, before
    return text.replace(before,after)
edit=original.replace("OriginalSourceTurnIdentity","OriginalSourceTurnIssuerIdentity")
edit=replace_once(edit,"    turn: OriginalSourceTurnIssuerIdentity,","    source: OriginalSourceTurnIssuerIdentity,")
edit=replace_once(edit,"let turn = effect.work_source_turn().ok_or_else(invalid)?;","let source = effect.work_source_turn().ok_or_else(invalid)?.issuer();")
edit=replace_once(edit,"Self { worksheet, turn, limit,","Self { worksheet, source, limit,")
edit=replace_once(edit,"effect.work_source_turn() != Some(self.turn)","effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.source)")
fixture=(source/"fixture.rs").read_text()
fixture=replace_once(fixture,"use real_source::OriginalSourceTurnIdentity;","use real_source::OriginalSourceTurnIdentity;")
fixture=replace_once(fixture,"pub use super::real_source::OriginalSourceTurnIdentity;","pub use super::real_source::{OriginalSourceTurnIdentity, OriginalSourceTurnIssuerIdentity};")
fixture=replace_once(fixture,"pub enum XlsxCellValue { Formula{","pub enum XlsxCellValue { Number(f64), Formula{")
fixture=replace_once(fixture,'#[path="native-pages.rs"]', '#[path="../master-canonical-emission/native-pages.rs"]')
fixture=replace_once(fixture,'include!("native-completion.rs");','include!("../master-canonical-emission/native-completion.rs");')
fixture+=(ticket/"paste-mutation-issuer-test.inc").read_text()
for name,content in [("emission.rs",edit),("fixture.rs",fixture)]: (dest/name).write_text(content)
r=subprocess.run(["rustup","which","rustc"],capture_output=True,text=True,check=True)
compiler=r.stdout.strip()
bin_path=dest/"fixture"
subprocess.run([compiler,"--edition","2024","--test",str(dest/"fixture.rs"),"-o",str(bin_path),"-Awarnings"],check=True)
subprocess.run([str(bin_path.resolve()),"--quiet"],check=True)
manifest={str(f.relative_to(generated)):hashlib.sha256(f.read_bytes()).hexdigest() for f in [source/"emission.rs",source/"native-pages.rs",dest/"emission.rs",dest/"fixture.rs"]}
(dest/"sources.json").write_text(json.dumps(manifest,indent=2)+"\n")

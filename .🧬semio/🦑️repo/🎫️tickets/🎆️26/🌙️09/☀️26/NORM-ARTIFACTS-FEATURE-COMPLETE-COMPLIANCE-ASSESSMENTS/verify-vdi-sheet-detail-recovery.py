"""🧪 Exercise actual sheet-detail formatting with its nullable edition and draft."""
from pathlib import Path
import os
import subprocess
import tempfile

base = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (base / "🖐️handcrafted/🪟️windows/📚️sheets/🦀️.rs").read_text()
functions = source[source.index("fn count("):source.index("#[cfg(test)]")]
model = (base / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
assert "SheetId, PART_37_DRAFT, SHEET_ENTRIES" in model
program = '''#[derive(Clone,Copy,PartialEq)] enum Locale {En,De}
fn chrome<'a>(en:&'a str,de:&'a str,locale:Locale)->&'a str{if locale==Locale::De{de}else{en}}
struct SheetRow {status:&'static str,domains:String,edition:Option<String>,related_draft:Option<String>,products:usize}
''' + functions + '''
fn main(){for locale in [Locale::En,Locale::De]{let mut row=SheetRow{status:"project",domains:"heating".into(),edition:None,related_draft:None,products:0};let project=detail(&row,locale);assert!(!project.contains("edition")&&!project.contains("Ausgabe"));row.edition=Some("2011-11".into());row.related_draft=Some("2022-11".into());let result=detail(&row,locale);assert!(result.contains("2011-11")&&result.contains("2022-11"));assert!(result.contains(chrome("Related draft","Zugehöriger Entwurf",locale)));}println!("actual sheet formatter: two locales, absent edition and related draft passed");}
'''
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = next(Path(".cache/b/t/m/r").rglob("bin/rustc")).resolve()
with tempfile.TemporaryDirectory(prefix="vdi-sheet-detail-", dir=generated) as work:
    source_path = Path(work) / "main.rs"
    binary = Path(work) / "test"
    source_path.write_text(program)
    subprocess.run([rustc, "--edition=2021", source_path, "-o", binary], check=True)
    subprocess.run([binary], check=True)

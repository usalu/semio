from pathlib import Path
import json
import os
import re
import subprocess
import sys

ticket = Path(__file__).parent
root = Path(sys.argv[1])
pages = root / "📚️pages"
fixture = json.loads((pages / "🧪️tests/🔣️.json").read_text())
source = (pages / "🦀️.rs").read_text()
state = (root / "📜️export-contract-and-state/🦀️.rs").read_text()
methods = re.findall(r"^    (?:pub\(super\) )?fn (?:page_ordinal_for_item|current_page)\(.*?^    }", source, re.M | re.S)
sections = re.search(r"^pub\(super\) enum PdfSection \{.*?^\}", state, re.M | re.S)[0].replace("pub(super) ", "")
plans = ",".join(f"Page {{ first_item:{p['firstItem']}, items:{p['items']} }}" for p in fixture["pages"])
selected = ",".join(str(p["documentPage"]-1) for p in fixture["pages"])
forms = ",".join(f"Form {{ source:{f['source']} }}" for f in fixture["forms"])
cases = []
for case in fixture["cases"]:
    page = f"Some({case['documentPage']})" if case["documentPage"] else "None"
    cases.append(f"(PdfSection::{case['section']},{case['cursor']},{case['item']},{page})")
call = "job.current_page(section, cursor, item)" if "fn current_page(&self," in source else "job.current_page()"
harness = """
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
""" + sections + """
#[allow(dead_code)]
enum LayoutExportKind { Png, Svg, Pdf, Other }
struct Request { kind: LayoutExportKind }
struct Page { first_item:usize, items:usize }
struct Form { source:usize }
struct Cards(Vec<Form>);
impl Cards { fn form(&self, index:usize) -> Result<&Form, ()> { self.0.get(index).ok_or(()) } }
struct Selection<'a>(&'a [usize]);
impl Selection<'_> { fn nth(self, n:usize) -> Option<usize> { self.0.get(n).copied() } }
struct LayoutExportJob {
    request: Option<Request>, pdf_pages: Vec<Page>, cards: Cards, selected: Vec<usize>,
    pdf_section: PdfSection, pdf_cursor: usize, pdf_item_cursor:usize,
}
impl LayoutExportJob {
    fn selection(&self) -> Selection<'_> { Selection(&self.selected) }
    #[allow(dead_code)]
    fn encoding_page(&self) -> Option<usize> { self.selection().nth(self.pdf_cursor) }
""" + "\n".join(methods).replace("pub(super) ", "") + "\n}\n" + f"""
fn main() {{
    let mut job = LayoutExportJob {{
        request: Some(Request {{ kind:LayoutExportKind::Pdf }}), pdf_pages:vec![{plans}],
        cards:Cards(vec![{forms}]), selected:vec![{selected}],
        pdf_section:PdfSection::Header,pdf_cursor:0,pdf_item_cursor:0,
    }};
    for (section, cursor, item, expected) in [{",".join(cases)}] {{
        job.pdf_section=section;
        job.pdf_cursor=cursor;
        job.pdf_item_cursor=item;
        assert_eq!({call}, expected, "{{section:?}}");
    }}
    println!("Passed {len(cases)} selected page ownership cases");
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / ("pdf-page-owner-probe.exe" if os.name == "nt" else "pdf-page-owner-probe")
subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", str(binary), "-"], input=harness, text=True, check=True)
try:
    subprocess.run([str(binary.resolve())], check=True)
finally:
    binary.unlink(missing_ok=True)

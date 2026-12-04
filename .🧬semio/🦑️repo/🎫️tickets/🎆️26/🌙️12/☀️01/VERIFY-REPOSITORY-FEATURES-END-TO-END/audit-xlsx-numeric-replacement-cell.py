"""🧪 Exercise actual numeric replacement construction and capacity return at every interruption."""
from pathlib import Path
from xml.dom import minidom
import json
import tempfile
import subprocess

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-replacement-selection.py"
setup = fixture.read_text().split("\nwith tempfile.TemporaryDirectory")[0]
sample = {"__file__": str(fixture), "__name__": "numeric_replacement_fixture"}
exec(compile(setup, str(fixture), "exec"), sample)
support = sample["support"]
paths = sample["mounts"]
glue = r'''
fn body(old:XmlNode, new:XmlNode, number:XlsxCellValue, removed:Option<usize>){
    let before=Ref{value:&old,id:2};
    let value=Ref{value:&number,id:3};
    let wrong=Ref{value:&number,id:9};
    let unchanged=old==new;
    let mut reached=false;
    for cut in 0..800 {
        let mut layout=Some(NumericReplacementLayout::select(before,value,removed).unwrap());
        let mut cell=None; let mut used=0; let mut actual=None; let mut output=None;
        let (quote,work)=NumericReplacementCell::receive_quote();
        assert!(NumericReplacementCell::receive(&mut layout,before,wrong,&mut cell,&mut issued(&mut used,&mut actual,quote,work)).is_err());
        assert_eq!(used,0);
        NumericReplacementCell::receive(&mut layout,before,value,&mut cell,&mut issued(&mut used,&mut actual,quote,work-1)).unwrap();
        assert!(layout.is_some()&&cell.is_none()&&used==0);
        NumericReplacementCell::receive(&mut layout,before,value,&mut cell,&mut issued(&mut used,&mut actual,quote,work)).unwrap();
        let mut cell=cell.unwrap();
        assert!(layout.is_none());
        let mut bytes=0;
        for _ in 0..cut {
            let (quote,work)=cell.next_quote(before,value).unwrap();
            assert!(cell.next_quote(before,wrong).is_err());
            let prior=used;
            actual=None;
            let mut foreign_effect=issued(&mut used,&mut actual,quote,work);
            foreign_effect.source=Some(Turn(8));
            assert!(cell.advance(before,value,&mut output,&mut foreign_effect).is_err());
            assert_eq!(prior,used);
            let denied=cell.advance(before,value,&mut output,&mut issued(&mut used,&mut actual,quote,work-1)).unwrap();
            assert!(matches!(denied,RetainedCloneStep::Progress(_))&&used==prior&&actual.is_none()&&output.is_none());
            let before_count=ALLOCATIONS.load(Ordering::Relaxed);
            let mut fresh=issued(&mut used,&mut actual,quote,work);
            fresh.source=Some(Turn(107));
            let step=cell.advance(before,value,&mut output,&mut fresh).unwrap();
            let mark=step.progress();
            assert!(used-prior<=u128::from(work)&&mark.copied_bytes<=quote.copy_bytes);
            assert_eq!(mark.retained_capacity_bytes,actual.unwrap_or(0));
            bytes+=mark.retained_capacity_bytes;
            if matches!(step,RetainedCloneStep::Complete(_)) {
                assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),before_count);
                assert_eq!(cell.unchanged(),unchanged);
                if unchanged { assert!(output.is_none()); }
                else { assert!(cell.terminal_is_empty()); assert_eq!(output.as_ref(),Some(&new)); }
                reached=true; break;
            }
        }
        while !cell.terminal_is_empty() {
            let (quote,work)=cell.close_quote().unwrap();
            let prior=used;
            actual=None;
            let mut foreign_effect=issued(&mut used,&mut actual,quote,work);
            foreign_effect.source=Some(Turn(8));
            assert!(cell.close(&mut foreign_effect).is_err());
            assert_eq!(prior,used);
            let step=cell.close(&mut issued(&mut used,&mut actual,quote,work-1)).unwrap();
            assert!(matches!(step,RetainedCloneStep::Progress(_))&&used==prior);
            let mut fresh=issued(&mut used,&mut actual,quote,work);
            fresh.source=Some(Turn(207));
            let mark=cell.close(&mut fresh).unwrap().progress();
            assert_eq!(mark.released_bytes,quote.release_bytes);
            assert!(used-prior<=u128::from(work)&&actual.is_none());
            bytes-=mark.released_bytes;
        }
        if reached { assert_eq!(bytes==0,unchanged); break; }
        assert_eq!(bytes,0);
    }
    assert!(reached);
}
'''
encode = sample["encode"]
namespace = sample["namespace"]
cases = [(case["original"], "9") for case in sample["cases"] if case["computedAccepts"]]
cases.append(('<值:c r="A1" foo="" t="n" bar="東京🙂"><值:v>12.5</值:v></值:c>', "0.000000000000000000000000000125"))
prefix = "qualifier" * 11
cases += [
    ("<c><v>12.5</v></c>", "12.5"),
    ('<c t="n"><v>12.5</v></c>', "12.5"),
    ("<c><v><![CDATA[12.5]]></v></c>", "12.5"),
    (f"<{prefix}:c><{prefix}:v>12.5</{prefix}:v></{prefix}:c>", "12.5"),
]
rust = []
for raw, spelling in cases:
    document = minidom.parseString(f'<row xmlns="{namespace}" xmlns:值="{namespace}" xmlns:{prefix}="{namespace}">{raw}</row>')
    original = document.documentElement.firstChild
    after = original.cloneNode(deep=True)
    removed = next((i for i in range(original.attributes.length) if original.attributes.item(i).name == "t"), None)
    if removed is not None:
        after.removeAttribute("t")
    qualified = f"{original.prefix}:v" if original.prefix else "v"
    v = document.createElementNS(namespace, qualified)
    v.appendChild(document.createTextNode(spelling))
    if after.firstChild:
        after.replaceChild(v, after.firstChild)
    else:
        after.appendChild(v)
    removed = "None" if removed is None else f"Some({removed})"
    rust.append(f"body({encode(original)},{encode(after)},XlsxCellValue::Number({spelling}_f64),{removed});")

direct_fixture = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/↩️retained-inverse/🧪️tests/🧫️fixtures/direct.json'
def node(raw):
    return minidom.parseString(f'<row xmlns="{namespace}" xmlns:值="{namespace}">{raw}</row>').documentElement.firstChild

direct = json.loads(Path(direct_fixture).read_text())
for case in direct:
    original = node(case["original"])
    rebuilt = node(case["rebuilt"])
    type_index = next((i for i in range(original.attributes.length) if original.attributes.item(i).name == "t"), None)
    type_index = "None" if type_index is None else f"Some({type_index})"
    value = "Empty" if case["value"] is None else f'Boolean({str(case["value"]).lower()})'
    rust.append(f"body({encode(original)},{encode(rebuilt)},XlsxCellValue::{value},{type_index});")

with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    main.write_text(support + "\n" + paths + "\n" + sample["checks"] + sample["glue"] + glue + "fn main(){" + "".join(rust) + "}")
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print(f"Actual funded direct-cell construction matched independent XML and returned exact paid capacity at every cut across {len(cases) + len(direct)} cases")

"""🧪️ Compare exact native XML text decoders against XML ElementTree and same-host samples."""
import json
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from shutil import which

ticket = Path(__file__).parent
live = Path(sys.argv[1]).read_text()
match = re.search(r"pub fn xml_unescape_text\([^\n]*\n[\s\S]*?\n\}", live)
assert match
baseline = match.group(0).replace("pub fn xml_unescape_text", "fn baseline", 1)
candidate = (ticket / "xml-text-span-candidate.rs").read_text()
fixture = json.loads((ticket / "xml-text-span.json").read_text())
checks = []
for raw in fixture["valid"]:
    decoded = ET.fromstring("<sample>" + raw + "</sample>").text or ""
    check = json.dumps(raw, ensure_ascii=False)
    expected = json.dumps(decoded, ensure_ascii=False)
    checks.append(f"assert_eq!(baseline({check}).as_deref().unwrap(),{expected});")
    checks.append(f"assert_eq!(xml_unescape_text({check}).as_deref().unwrap(),{expected});")
for raw in fixture["invalid"]:
    try:
        ET.fromstring("<sample>" + raw + "</sample>")
    except ET.ParseError:
        pass
    else:
        raise AssertionError(raw)
    check = json.dumps(raw, ensure_ascii=False)
    checks.append(f"assert!(baseline({check}).is_err());")
    checks.append(f"assert_eq!(xml_unescape_text({check}),baseline({check}));")
for row in fixture["extensions"]:
    check = json.dumps(row["source"], ensure_ascii=False)
    expected = json.dumps(row["decoded"], ensure_ascii=False)
    checks.append(f"assert_eq!(baseline({check}).as_deref().unwrap(),{expected});")
    checks.append(f"assert_eq!(xml_unescape_text({check}).as_deref().unwrap(),{expected});")
driver = """
use std::{hint::black_box,time::Instant};
type Decode = fn(&str)->Result<String,String>;
fn sample(f:Decode,input:&str,iterations:u32)->f64{
    let start=Instant::now();
    for _ in 0..iterations {black_box(f(black_box(input)).unwrap());}
    start.elapsed().as_nanos() as f64 / iterations as f64
}
fn median(input:&mut [f64])->f64 {
    input.sort_unstable_by(f64::total_cmp);
    input[input.len()/2]
}
fn main(){
    {checks}
    for (name,input,n) in [
        ("plain-large","abc🌿".repeat(150000),16),
        ("plain-label","Draw Farben 🌿".to_owned(),20000),
        ("sparse-entities",("abc🌿".repeat(3000)+"&amp;").repeat(49),16),
        ("dense-entities","&amp;é&lt;&#x1F33F;".repeat(3000),24),
    ]{
        let mut old=Vec::new();
        let mut new=Vec::new();
        assert_eq!(baseline(&input),xml_unescape_text(&input));
        for run in 0..9{
            let (a,b)=if run%2==0{let a=sample(baseline,&input,n);(a,sample(xml_unescape_text,&input,n))}else{let b=sample(xml_unescape_text,&input,n);(sample(baseline,&input,n),b)};
            if run>=2{old.push(a);new.push(b);}
        }
        println!("{name} bytes={} old_ns={:.1} new_ns={:.1}",input.len(),median(&mut old),median(&mut new));
    }
}
"""
generated = ticket / "🗑️generated/performance-dec10"
harness = generated / "xml-span-bench.rs"
harness.write_text(baseline + "\n" + candidate + "\n" + driver.replace("{checks}", "\n".join(checks)))
binary = generated / "xml-span-bench"
subprocess.run([which("rustup"), "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-O", str(harness), "-o", str(binary)], check=True)
print("Python ElementTree confirmed", len(fixture["valid"]), "valid", len(fixture["invalid"]), "invalid", flush=True)
subprocess.run([str(binary)], check=True)

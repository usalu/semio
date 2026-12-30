from pathlib import Path
import json, subprocess, sys
root = Path.cwd()
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs"
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧪️tests/🧫️fixtures/🧮️memory-warning/🔣️.json"
out = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/guest-memory-warning-probe"
text = source.read_text()
if "fn guest_memory_pressure_warning(" not in text:
    assert "install-peak ceiling" not in text, "existing warning incorrectly claims an installation ceiling"
start = text.index("fn guest_memory_pressure_warning(")
brace = text.index("{", start)
depth = 1
end = brace + 1
while depth:
    depth += (text[end] == "{") - (text[end] == "}")
    end += 1
function = text[start:end]
main = r"""
fn main() {
 let a:Vec<String>=std::env::args().skip(1).collect();
 let n=|i:usize|a[i].parse::<usize>().unwrap();
 let result=guest_memory_pressure_warning(n(0),n(1),n(2),a[3]=="true",n(4),n(5),n(6));
 println!("{}",result.unwrap_or_default());
}
"""
out.parent.mkdir(parents=True, exist_ok=True)
subprocess.run(["rustc","--edition=2021","-o",str(out),"-"], input=function+main,text=True,check=True)
data=json.loads(fixture.read_text()); threshold=data["thresholdPercent"]
for row in data["cases"]:
    b,w,g,r=row["bytes"],row["witnessed"],row["grant"],row["reported"]
    ceiling=g*threshold//100; percent=b*100//g if g else 0
    expected=(f"guest linear memory at {b} B — {percent}% of the {g} B budget (~{b//1048576} MiB of ~{g//1048576} MiB), at or above the {threshold}% lifetime warning threshold" if b>w and b>=ceiling and not r else "")
    assert (row["expected"] or "")==expected, row["name"]
    actual=subprocess.check_output([str(out),str(b),str(w),str(ceiling),str(r).lower(),str(percent),str(g),str(threshold)],text=True).rstrip("\n")
    assert actual==expected,(row["name"],actual,expected)
    print(row["name"],"ok")

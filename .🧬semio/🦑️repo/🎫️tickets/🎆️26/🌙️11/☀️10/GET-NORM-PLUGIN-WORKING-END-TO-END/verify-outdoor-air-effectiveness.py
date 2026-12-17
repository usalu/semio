from pathlib import Path
import math, sqlite3, sys
w=Path("✏️s/🔌️plugins/📕️norm")
s=next(w.glob("🗿️artifacts/*din16798/**/✳️any"))
c=s/"🧬️schema/💡️inferences/⚖️checks/📜️annex-parameters-and-parts/🦀️.rs"
v=s/"🧪️tests/🧫️fixtures/outdoor-air-effectiveness.tsv"
with sqlite3.connect(":memory:") as db:
    for name,q,e,expected in (line.split("\t") for line in v.read_text().splitlines()):
        q,e = float(q),float(e)
        x, = db.execute("SELECT CASE WHEN ?1 BETWEEN 0.0 AND ?3 AND ?2 > 0.0 AND ?2 <= ?3 AND ?1 / ?2 <= ?3 THEN ?1 / ?2 END", (q,e,sys.float_info.max)).fetchone()
        assert x == (None if expected=="-" else float(expected)), (name, x, expected)
print("Independent SQLite outdoor-air oracle passed")
if len(sys.argv)>1:
    source=c.read_text()
    start=source.index("    pub fn project_outdoor_air_at_diffusers_m3_h(")
    body=source.index("{",start)
    depth=0
    for end, ch in enumerate(source[body:],body):
        depth+=(ch=="{")-(ch=="}")
        if depth==0: break
    d=Path(sys.argv[1])
    d.write_text(source[start:end+1]+''' 
fn main() {
    for line in include_str!(VECTORS).lines() {
        let fields: Vec<_> = line.split('\\t').collect();
        let actual = project_outdoor_air_at_diffusers_m3_h(fields[1].parse().unwrap(), fields[2].parse().unwrap());
        assert_eq!(actual, fields[3].parse().ok(), "{}", fields[0]);
    }
    println!("Actual DIN EN 16798 diffusor correction passed the neutral vectors");
}
'''.replace("VECTORS",'"'+str(v.resolve())+'"'))

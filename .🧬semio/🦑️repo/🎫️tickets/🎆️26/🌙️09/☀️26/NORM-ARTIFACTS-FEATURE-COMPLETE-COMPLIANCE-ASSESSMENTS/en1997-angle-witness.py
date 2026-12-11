from pathlib import Path
import json, sqlite3, subprocess, tempfile

base = Path.cwd() / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
source = (base / "🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🏛️foundations/🦀️.rs").read_text()
fixture = json.loads((base / "🧪️tests/🧫️fixtures/📇️catalogue/sliding-angle.json").read_text())
start = source.index("fn geo_f04(")
opening = source.index("{", start)
level, end = 1, opening + 1
while level:
    level += (source[end] == "{") - (source[end] == "}")
    end += 1
function = source[start:end]
rust = """struct Factors { gamma_g:f64, gamma_q:f64, gamma_cu:f64, gamma_phi:f64, gamma_r_e:f64, gamma_r_h:f64 }
struct Case { angle:f64 }
impl Case {
 fn factors(&self)->Factors { Factors { gamma_g:1.0, gamma_q:1.5, gamma_cu:1.0, gamma_phi:1.0, gamma_r_e:1.0, gamma_r_h:1.0 } }
 fn n(&self,k:&str)->Result<f64,String> { Ok(match k { "h_g"=>1.0, "v_k"=>400000.0, "delta_deg"=>self.angle, _=>return Err(k.into()) }) }
 fn o(&self,_:&str,d:f64)->f64 { d }
 fn opt(&self,_:&str)->Option<f64> { None }
 fn positive(&self,k:&str)->Result<f64,String> { let v=self.n(k)?; if v>0.0 { Ok(v) } else { Err(k.into()) } }
}
struct Outcome { key:&'static str, capacity:f64 }
impl Outcome {
 fn force(k:&'static str,_:&str,_:&str,_:f64,v:f64)->Self { Self { key:k, capacity:v } }
 fn newton(k:&'static str,_:&str,_:&str,v:f64)->Self { Self { key:k, capacity:v } }
}
type R = Result<Vec<Outcome>,String>;
fn rad(x:f64)->f64 { x.to_radians() }
""" + function + """
fn main() { for angle in [20.0, 0.0, -1.0, 90.0, 120.0] { match geo_f04(&Case{angle}) { Ok(rows)=>println!("{:.12}", rows.iter().find(|r| r.key == "r_t_k").unwrap().capacity), Err(_)=>println!("invalid") } } }
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
    file, exe = Path(d)/"angle.rs", Path(d)/"angle"
    file.write_text(rust)
    subprocess.run(["rustc", "--crate-name", "angle_witness", str(file), "-o", str(exe)], check=True)
    lines = subprocess.check_output([str(exe)], text=True).splitlines()
    sql = sqlite3.connect(":memory:")
    for row, line in zip(fixture["cases"], lines):
        if row.get("invalid"): assert line == "invalid", (row,line)
        else:
            expected = sql.execute("select ? * tan(? * pi() / 180)", (fixture["verticalPermanentN"],row["angleDeg"])).fetchone()[0]
            assert abs(float(line)-expected) < 1e-6 and abs(expected-row["expectedResistanceN"]) < 1e-6, (row,line)
    print("production GEO-F04: two valid angles match SQLite, three invalid angles rejected")
if not any(generated.iterdir()): generated.rmdir()

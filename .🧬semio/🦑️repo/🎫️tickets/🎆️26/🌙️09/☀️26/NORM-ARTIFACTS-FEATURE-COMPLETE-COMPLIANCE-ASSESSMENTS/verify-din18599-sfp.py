"""🌬️ Compare the production fan-power function with an independent SQLite calculation."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema'
source = base / '💡️inferences/⚖️checks/🌬️fan-specific-power/🦀️.rs'
fixture = json.loads((base / '🧪️tests/⚖️compliance/🧫️fixtures/🌬️sfp.json').read_text(encoding='utf-8'))
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
driver = generated / 'sfp-oracle.rs'
binary = generated / 'sfp-oracle'
relative = os.path.relpath(source, generated)
driver.write_text('#[path = '+json.dumps(relative,ensure_ascii=False)+'] mod production;\n'+'''use std::io::{self,BufRead};
fn main(){for line in io::stdin().lock().lines(){let line=line.unwrap();let mut v=line.split_whitespace().map(|x|x.parse::<f64>().unwrap());match production::specific_fan_power(v.next().unwrap(),v.next().unwrap()){Some(x)=>println!("{x:.12}"),None=>println!("invalid")}}}
''',encoding='utf-8')
try:
    subprocess.run(['repo','capacity','run','--memory=768','--','repo','tools','exec','--light','rustup','--','run','stable','rustc','--edition','2024',str(driver),'-o',str(binary)],cwd=root,check=True)
    rows = fixture['examples']+fixture['invalid']
    output = subprocess.check_output([binary],input=''.join(f'{r["fanPowerW"]} {r["airflowM3H"]}\n' for r in rows)+'NaN 3600\n100 inf\n1.7976931348623157e308 2.2250738585072014e-308\n',text=True).splitlines()
    assert output[len(rows):] == ['invalid'] * 3
    output = output[:len(rows)]
    with sqlite3.connect(':memory:') as db:
        for row, observed in zip(rows, output, strict=True):
            expected = db.execute('select case when ? >= 0 and ? > 0 then ? / (? / 3600.0) end',(row['fanPowerW'],row['airflowM3H'],row['fanPowerW'],row['airflowM3H'])).fetchone()[0]
            if expected is None: assert observed == 'invalid'
            else: assert abs(float(observed)-expected)<1e-8 and abs(expected-row['expectedWPerM3S'])<1e-8
    print(f'{len(rows)} production results matched SQLite and fixture values; 3 non-finite/overflow cases refused')
finally:
    driver.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)

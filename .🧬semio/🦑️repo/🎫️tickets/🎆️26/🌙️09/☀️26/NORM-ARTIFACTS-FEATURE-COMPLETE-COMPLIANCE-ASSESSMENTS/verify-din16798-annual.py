import csv
import pathlib
import sqlite3
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(p.parent for p in ticket.parents if p.name == '.🧬semio')
fixture = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/**/🌀️vent-and-envelope-evaluation/slovenia-annual.tsv'))
with fixture.open(encoding='utf-8', newline='') as f:
    rows = list(csv.DictReader(f, delimiter='\t'))
generated = ticket / '🗑️generated'; generated.mkdir(exist_ok=True)
source = generated / 'din16798-annual.rs'; binary = source.with_suffix('.exe')
source.write_text('#[path = ' + repr(str(fixture.with_name('slovenia-monthly.rs'))).replace("'", '"') + '] mod production;\n' + r'''
use std::io::{self,BufRead};
fn main(){ for line in io::stdin().lock().lines(){let line=line.unwrap();let f:Vec<_>=line.split('\t').collect();let hours:Vec<_>=f[1].split(',').collect();let year=f[0].parse().unwrap();let supply=f[2].parse().ok();let extract=f[3].parse().ok();let factor=f[4].parse().ok();let monthly=std::array::from_fn(|i|production::monthly_energy_kwh("slovenianSimplified","documented",year,i as u32+1,hours[i].parse().ok(),supply,extract,factor));match production::annual_energy_kwh(monthly){Some(v)=>println!("{v:.8}"),None=>println!("invalid")}}}
''', encoding='utf-8')
compiler = sys.argv[1:] or ['repo','tools','exec','--light','rustc','--']
subprocess.run(compiler+['--edition','2021',str(source),'-o',str(binary)],check=True,cwd=root)
keys=('year','hours_by_month','supply_kw','extract_kw','factor')
actual=subprocess.check_output([str(binary)],input=''.join('\t'.join(row[k] for k in keys)+'\n' for row in rows),text=True).splitlines()
assert len(rows)==len(actual)
db=sqlite3.connect(':memory:')
for row,result in zip(rows,actual):
    if row['annual_kwh']=='invalid': assert result=='invalid',row['id'];continue
    hours=[float(x) for x in row['hours_by_month'].split(',')]
    computed=db.execute('SELECT sum(value * (? + ?) * ?) FROM json_each(?)',(float(row['supply_kw']),float(row['extract_kw']),float(row['factor']),'['+','.join(map(str,hours))+']')).fetchone()[0]
    assert abs(float(result)-computed)<1e-8 and abs(computed-float(row['annual_kwh']))<1e-8,row['id']
print('Production Rust and SQLite agree on',len(rows),'annual cases.')

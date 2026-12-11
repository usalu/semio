import csv,json,pathlib,sqlite3,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio')
r=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue'
with (r/'🧪️tests/🔬️unit/silo-anchor-connection.tsv').open() as f:cases=list(csv.DictReader(f,delimiter='\t'))
kernel=r/'🧮️evaluators/silo-anchor-connection.rs';out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);rust=out/'en1998-silo-anchor.rs';binary=out/'en1998-silo-anchor.exe';db=sqlite3.connect(':memory:')
lines=['#[path = '+json.dumps(str(kernel),ensure_ascii=False)+'] mod subject;','fn main(){']
for c in cases:
 values=[None if c[k]=='-' else float(c[k]) for k in ('anchor','structure','foundation')];source='' if c['source']=='-' else c['source'];confirmed=c['basis']=='confirmed'
 for i in [1,2]:
  status=db.execute("select case when ? = 0 or length(trim(?)) = 0 or ? is null or ? <= 0 or abs(1.25 * ?) > 1.7976931348623157e308 or ? is null or ? < 0 then 'unverified' when ? >= 1.25 * ? then 'pass' else 'fail' end",(confirmed,source,values[0],values[0],values[0],values[i],values[i],values[i],values[0])).fetchone()[0]
  assert status==c['structure_status' if i==1 else 'foundation_status'],(c['id'],status)
 opt=lambda v:'None' if v is None else 'Some('+repr(v)+')'
 args=','.join([str(confirmed).lower(),json.dumps(source),*(opt(x) for x in values)])
 expected=[c['structure_status'],c['foundation_status']];lines.append(f'let rows=subject::connection_resistances({args});')
 for i,status in enumerate(expected):
  lines.append(f'assert_eq!(rows[{i}].map(|(d,c)| if c>=d {{"pass"}} else {{"fail"}}).unwrap_or("unverified"),"{status}","{c["id"]}");')
lines.append('println!("Production silo anchor connection model matches independent SQLite vectors.");}')
rust.write_text('\n'.join(lines));compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary)],cwd=root,check=True)

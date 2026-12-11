import csv,json,pathlib,sqlite3,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio')
r=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📇️catalogue'
with (r/'🧪️tests/🔬️unit/angle-one-leg.tsv').open() as f: cases=list(csv.DictReader(f,delimiter='\t'))
kernel=r/'🧮️evaluators/angle-one-leg.rs'; out=pathlib.Path(__file__).parent/'🗑️generated'; out.mkdir(exist_ok=True); rust=out/'en1993-single-angle.rs'; binary=out/'en1993-single-angle.exe'; db=sqlite3.connect(':memory:')
lines=['#[path = '+json.dumps(str(kernel),ensure_ascii=False)+'] mod subject;','fn main(){']
for c in cases:
 vals=[None if c[k]=='-' else float(c[k]) for k in ('d0','p1','e2','t','anet','fu','gamma')]; d,p,e,t,a,fu,g=vals
 valid=c['basis']=='confirmed' and c['source']!='-' and all(v is not None and v>0 for v in (d,fu,g))
 if c['bolts']=='one': valid=valid and all(v is not None and v>0 for v in (e,t)) and e>d/2
 else: valid=valid and all(v is not None and v>0 for v in (p,a))
 actual=None
 if valid:
  actual=db.execute("select case when ? = 'one' then 2*(?-?/2)*?*?/? else (case when ?='two' then 0.4 else 0.5 end + (case when ?='two' then 0.3 else 0.2 end)*max(0,min(1,(?/ ? - 2.5)/2.5)))*?*?/? end",(c['bolts'],e,d,t,fu,g,c['bolts'],c['bolts'],p,d,a,fu,g)).fetchone()[0]
 expected=None if c['expected']=='-' else float(c['expected']); assert (actual is None and expected is None) or (actual is not None and expected is not None and abs(actual-expected)<1e-6),(c['id'],actual,expected)
 opt=lambda v:'None' if v is None else 'Some('+repr(v)+')'
 args=','.join([json.dumps(c['basis']),json.dumps('' if c['source']=='-' else c['source']),json.dumps(c['bolts']),*(opt(x) for x in vals)])
 assertion='assert!(v.is_none());' if expected is None else f'assert!((v.unwrap()-{expected}).abs()<1e-6,"{c["id"]}");'
 lines.append(f'let v=subject::angle_resistance({args});{assertion}')
lines.append('println!("Production angle model matches independent SQLite vectors.");}');rust.write_text('\n'.join(lines)); compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--']; subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True); subprocess.run([str(binary)],cwd=root,check=True)

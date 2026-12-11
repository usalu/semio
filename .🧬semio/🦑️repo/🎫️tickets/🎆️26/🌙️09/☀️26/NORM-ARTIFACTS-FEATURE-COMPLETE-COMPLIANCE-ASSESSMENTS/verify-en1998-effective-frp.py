import csv,json,pathlib,sqlite3,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio');b=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/🧱️retrofit';db=sqlite3.connect(':memory:')
with (b/'frp-effective.tsv').open() as f:
 for c in csv.DictReader(f,delimiter='\t'):
  x={k:float(c[k]) for k in ('b','h','r','t','e','fu','fc')};eps={'carbon':.015,'aramid':.015,'glass':.02}.get(c['material']);valid=eps is not None and min(x.values())>0 and 2*x['r']<=min(x['b'],x['h'])
  if valid:
   alpha,rho,stress=db.execute('select 1.0-((?-2*?)*(?-2*?)+(?-2*?)*(?-2*?))/(3.0*?*?),2.0*? / ?,min(?,?*?)*min(0.5,1.0-0.7*(2.0*?/?)*min(?,?*?)/?)',(x['b'],x['r'],x['b'],x['r'],x['h'],x['r'],x['h'],x['r'],x['b'],x['h'],x['t'],x['b'],x['fu'],x['e'],eps,x['t'],x['b'],x['fu'],x['e'],eps,x['fc'])).fetchone();valid=0<alpha<=1 and stress>0
  if valid:
   actual=[alpha,rho,stress,alpha*rho*stress/x['fc']];assert all(abs(a-float(c[k]))<1e-9 for a,k in zip(actual,('alpha','rho','stress','parameter'))),c['id']
  else:assert all(c[k]=='NA' for k in ('alpha','rho','stress','parameter')),c['id']
out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);binary=out/'en1998-effective-frp.exe';kernel=b/'🧵️frp-effective/🦀️.rs';compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021','--crate-name','effective_frp','--test',str(kernel),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary)],cwd=root,check=True);print('Ten corrected A.35/A.36 vectors agree with independent SQLite and actual Rust.')

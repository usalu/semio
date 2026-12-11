import csv,json,pathlib,sqlite3,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio');b=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/🧱️retrofit';fixture=b/'frp-rect-splice.tsv';kernel=b/'🧵️frp-splice/🦀️.rs';db=sqlite3.connect(':memory:')
with fixture.open() as f:
 for row in csv.DictReader(f,delimiter='\t'):
  x={k:float(v) for k,v in row.items() if k not in ('id','pressure','thickness')};valid=x['width']>0 and x['height']>0 and x['radius']>0 and 2*x['radius']<=min(x['width'],x['height']) and x['existing']>=0
  pressure=db.execute('select ?*? / ((?/(2*?)+2*(?+?))*?)',(x['bar_area'],x['strength'],x['perimeter'],x['count'],x['bar_diameter'],x['cover'],x['length'])).fetchone()[0];valid=valid and pressure>x['existing']
  if valid:
   thickness=db.execute('select ?*(?-?)/(2*?*0.001)/(2*?/max(?,?))',(x['width'],pressure,x['existing'],x['modulus'],x['radius'],x['width'],x['height'])).fetchone()[0];assert abs(pressure-float(row['pressure']))<1e-10 and abs(thickness-float(row['thickness']))<1e-10,row['id']
  else:assert row['pressure']=='NA' and row['thickness']=='NA',row['id']
out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);rust=out/'en1998-rect-splice.rs';binary=out/'en1998-rect-splice.exe';rust.write_text('fn positive(v:f64)->bool{v.is_finite()&&v>0.0}\n#[path = '+json.dumps(str(kernel),ensure_ascii=False)+'] mod subject;\n');compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021','--test',str(rust),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary),'rounded_rectangular_splice_vectors'],cwd=root,check=True);print('Eight rectangular vectors agree with independent SQLite and actual Rust.')

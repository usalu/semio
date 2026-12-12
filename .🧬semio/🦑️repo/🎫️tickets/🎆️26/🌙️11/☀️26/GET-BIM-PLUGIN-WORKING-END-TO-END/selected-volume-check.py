import json, sqlite3, subprocess
from pathlib import Path
p=Path(__file__).parent
rows=json.loads((p/'selected-volume-vectors.json').read_text())
patch=(p/'selected-volume-admission.patch').read_text().splitlines()
start=next(i for i,s in enumerate(patch) if s.startswith('+    let selected_volume ='))
end=next(i for i,s in enumerate(patch[start:],start) if s.startswith('     let body'))
code='\n'.join(s[1:] for s in patch[start:end] if s.startswith('+'))
assert 'lanes::volume_bytes(path)' in code and 'context.stop' in code
header='''use std::{path::PathBuf,cell::RefCell,ops::Index};
thread_local!{static FREE:RefCell<[Option<u64>;3]>=const{RefCell::new([None;3])};static LIMIT:RefCell<u64>=const{RefCell::new(0)};}
struct P{target:PathBuf,build:PathBuf,temporaries:PathBuf} struct C<'a>{compile:bool,stop:&'a dyn Fn()->bool}
struct Policy;struct Value; impl Index<&str> for Policy{type Output=Value;fn index(&self,_:&str)->&Value{static V:Value=Value;&V}} impl Value{fn as_u64(&self)->Option<u64>{Some(LIMIT.with(|x|*x.borrow()))}}
mod unit_policy{pub fn policy()->super::Policy{super::Policy}} mod lanes{pub fn volume_bytes(p:&std::path::Path)->Option<(u64,u64)>{let i=match p.to_str().unwrap(){"target"=>0,"build"=>1,_=>2};super::FREE.with(|x|x.borrow()[i]).map(|v|(v,v))}}
fn message(_:&str,_:&[(&str,String)])->String{String::new()}
fn run(compile:bool,selected:bool,cancelled:bool,free:[Option<u64>;3],limit:u64)->Result<(),i32>{FREE.with(|x|*x.borrow_mut()=free);LIMIT.with(|x|*x.borrow_mut()=limit);let stop=||cancelled;let context=C{compile,stop:&stop};let placed=selected.then(||P{target:"target".into(),build:"build".into(),temporaries:"temporary".into()});
'''
items=[]
for row in rows:
    vals=','.join('None' if x is None else f'Some({x}u64)' for x in row['free'])
    flags=','.join(str(row[k]).lower() for k in ('compile','selected','cancelled'))
    items.append(f'println!("{{:?}}",run({flags},[{vals}],{row["limit"]}));')
out=p/'🗑️generated';out.mkdir(exist_ok=True)
src=out/'selected-volume-law.rs';binary=out/'selected-volume-law';src.write_text(header+code+'\nselected_volume()\n}\nfn main(){\n'+'\n'.join(items)+'\n}\n')
subprocess.run(['repo','tools','exec','--light','rustc','--',str(src),'-o',str(binary)],check=True)
actual=subprocess.check_output([str(binary)],text=True).splitlines()
db=sqlite3.connect(':memory:')
for row,result in zip(rows,actual,strict=True):
    v=row['free']; oracle=db.execute('select case when not ? or not ? then "skip" when ? then "cancel" when ? is null or ? is null or ? is null then "unknown" when min(?,?,?) < ? then "short" else "admit" end',(row['compile'],row['selected'],row['cancelled'],*v,*v,row['limit'])).fetchone()[0]
    expected={'skip':'Ok(())','admit':'Ok(())','short':'Err(75)','unknown':'Err(75)','cancel':'Err(130)'}[row['expected']]
    assert oracle==row['expected'] and result==expected,(row,result,oracle)
print(f'{len(rows)} exact staged Rust guard vectors match independent SQLite')

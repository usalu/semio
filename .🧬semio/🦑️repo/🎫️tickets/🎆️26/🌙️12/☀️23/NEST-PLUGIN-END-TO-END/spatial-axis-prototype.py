from pathlib import Path
import json, re, sqlite3, subprocess, tempfile
engine = next(Path('✏️s').glob('🔌*/🪺*/⚙*'))
spatial = next(engine.glob('🧊*'))
fixture = json.loads((Path(__file__).parent/'spatial-axis-prototype.json').read_text())
module_names = [('search','🔁*'),('nester','🎛*'),('codec','💾*'),('place','📍*'),('verify','🔍*'),('squeeze','🫧*'),('rules','🧮*'),('snap','🧲*'),('load','🧺*'),('subset_sum','🔢*')]
modules = '\n'.join(f'#[path={json.dumps(str(next(spatial.glob(pattern+"/🦀*")).resolve()),ensure_ascii=False)}] mod {name};' for name,pattern in module_names)
intersection=next(spatial.glob('🔢*/📦*.rs')).resolve()
squeeze_source=next(spatial.glob('🫧*/🦀*')).read_text()
start=squeeze_source.index('    fn conflicts('); opening=squeeze_source.index('{',start); end=opening+1; depth=1
while depth:
 depth += (squeeze_source[end]=='{')-(squeeze_source[end]=='}'); end+=1
original=squeeze_source[start:end]
with sqlite3.connect(':memory:') as db:
 db.execute('create table boxes (i integer,x real,y real,z real)')
 db.executemany('insert into boxes values (?,?,?,?)',[(i,*row) for i,row in enumerate(fixture['positions'])])
 pairs=db.execute('select a.i,b.i from boxes a join boxes b on a.i < b.i where abs(a.x-b.x) < 1 and abs(a.y-b.y) < 1 and abs(a.z-b.z) < 1 order by a.i,b.i').fetchall()
assert pairs == [(0,1),(2,3),(4,5)]
positions='vec!['+','.join('['+','.join(str(float(v)) for v in row)+']' for row in fixture['positions'])+']'
expected='vec!['+','.join('('+str(a)+','+str(b)+')' for a,b in pairs)+']'
extremes='['+','.join('('+','.join(repr(float(row[key])) for key in ('size','origin','spacing','container'))+')' for row in fixture['extremes'])+']'
mixed=fixture['mixed']
vec=lambda rows:'vec!['+','.join('['+','.join(str(v) for v in row)+']' for row in rows)+']'
source=r'''
MODULES
#[path=INTERSECTION] mod box_intersection;
pub use semio_s_plugin_nest_solid::{boxes,math,model,problem,shape,voxels};
pub use nester::{inspect_layout, report, verify, SpatialModelPreparation, SpatialNester, SpatialNesterPreparation, SpatialPlacement, SpatialPose, SpatialPreparedModel, LANES, QUANTUM};
pub use problem::{Balance,ContainerShape,LoadingSide,Obstacle,OrientationPolicy,SpatialContainer,SpatialObjective,SpatialPart,SpatialProblem,SpatialRules,SpatialShape};
pub use semio_s_plugin_nest_foundation::{Advance,Amendment,Hold,Improvement,InstanceId,Layout,LiveLayout,NestMetrics,NestPhase,NestRefusal,ProblemMapping,StockId,Violation,ViolationKind,HISTORY_LIMIT};
use std::{collections::BTreeMap, sync::Arc}; use squeeze::penalty; use load::Context; use rules::Body;
struct Candidate { bodies:Vec<Body> }
impl Candidate { ORIGINAL
 fn adaptive(&self, context:&Context)->(usize,Vec<(usize,usize,f64)>) {
  let extent=|axis:usize| {let lo=self.bodies.iter().map(|b|b.bounds().min[axis]).fold(f64::INFINITY,f64::min);let hi=self.bodies.iter().map(|b|b.bounds().max[axis]).fold(f64::NEG_INFINITY,f64::max);hi-lo};
  let mut axis=0; for next in 1..3 {if extent(next)>extent(axis){axis=next;}}
  if axis==0 {return (0,self.conflicts(context));}
  let mut x_order:Vec<_>=(0..self.bodies.len()).collect();
  x_order.sort_by(|&a,&b| self.bodies[a].bounds().min[0].total_cmp(&self.bodies[b].bounds().min[0]).then(a.cmp(&b)));
  let mut rank=vec![0;self.bodies.len()]; for (i,&id) in x_order.iter().enumerate(){rank[id]=i;}
  let mut order:Vec<_>=(0..self.bodies.len()).collect();
  order.sort_by(|&a,&b|self.bodies[a].bounds().min[axis].total_cmp(&self.bodies[b].bounds().min[axis]).then(a.cmp(&b)));
  let mut out=Vec::new(); for (k,&i) in order.iter().enumerate(){let right=self.bodies[i].bounds().max[axis]+context.gap;for &j in order[k+1..].iter().take_while(|&&j|self.bodies[j].bounds().min[axis]<=right){let p=penalty(context,&self.bodies[i],&self.bodies[j]);if p>0.{out.push((i.min(j),i.max(j),p));}}}
  out.sort_by_key(|&(a,b,_)|(rank[a].min(rank[b]),rank[a].max(rank[b]))); (axis,out)
 }
}
fn main(){
 let positions=POSITIONS; let n=positions.len() as u32;
 let input=SpatialProblem{parts:vec![SpatialPart::new(SpatialShape::Box{size:[1.,1.,1.]},n.max(2000))], containers:vec![SpatialContainer::new(ContainerShape::Box{size:[5000.,5000.,30.]},1)],rules:SpatialRules::default()};
 let context=load::Context::new(model::Model::new(input)); let solid=context.solid(0,0).clone();
 let bodies:Vec<_>=positions.into_iter().enumerate().map(|(i,position)|Body{instance:InstanceId::new(0,i as u32),stock:StockId::new(0,0),rotation:math::IDENTITY,position,solid:Arc::clone(&solid)}).collect();
 for reverse in [false,true] {let mut rows=bodies.clone();if reverse{rows.reverse();} let candidate=Candidate{bodies:rows}; let original=candidate.conflicts(&context);let (axis,alternate)=candidate.adaptive(&context);assert_eq!(axis,1);assert_eq!(original,alternate);
  let mut sums=BTreeMap::new();for &(a,b,p) in &alternate{for i in [a,b]{*sums.entry(i).or_insert(0.0)+=p;}} let mut other=BTreeMap::new();for &(a,b,p) in &original{for i in [a,b]{*other.entry(i).or_insert(0.0)+=p;}}assert_eq!(sums,other);
  let weighted=|conflicts:&[(usize,usize,f64)]| {let mut load=BTreeMap::new();for &(a,b,p) in conflicts {let weight=1.0+((a+b)%3) as f64*0.3; for i in [a,b] {*load.entry(i).or_insert(0.0)+=p*weight;}} load};
  let lhs=weighted(&original);let rhs=weighted(&alternate);assert_eq!(lhs,rhs);
  for fraction in [0.0,0.2,0.5,0.999] {let choose=|load:&BTreeMap<usize,f64>| {let mut pick=fraction*load.values().sum::<f64>();load.iter().find(|(_,v)| {pick-=**v;pick<=0.0}).map(|(i,_)|*i)};assert_eq!(choose(&lhs),choose(&rhs));}
  if !reverse {let mut pairs:Vec<_>=original.iter().map(|&(a,b,_)|(a,b)).collect();pairs.sort();assert_eq!(pairs,EXPECTED);}
 }
 let mut varied_rules=SpatialRules::default();varied_rules.clearance=0.25;
 let varied_input=SpatialProblem{parts:vec![SpatialPart::new(SpatialShape::Box{size:[1.,1.,1.]},32)],containers:vec![SpatialContainer::new(ContainerShape::Box{size:[100.,100.,30.]},2)],rules:varied_rules};
 let varied=load::Context::new(model::Model::new(varied_input));let solid_varied=varied.solid(0,0).clone();
 for seed in 0..12u32 {let rows=(0..32u32).map(|i| {let x=1.+f64::from((i*7+seed*3)%11)*0.4;let y=1.+f64::from((i*13+seed)%17)*0.4;let z=1.+f64::from((i*5+seed)%4)*0.4;Body{instance:InstanceId::new(0,i),stock:StockId::new(0,i%2),rotation:math::IDENTITY,position:[x,y,z],solid:Arc::clone(&solid_varied)}}).collect();let case=Candidate{bodies:rows};assert_eq!(case.conflicts(&varied),case.adaptive(&varied).1);}
 let mut box_a=SpatialPart::new(SpatialShape::Box{size:BOX_A},8);box_a.clearance=PART_CLEARANCE;
 let box_b=SpatialPart::new(SpatialShape::Box{size:BOX_B},8);
 let mesh=SpatialPart::new(SpatialShape::Mesh{vertices:MESH_VERTICES,triangles:MESH_TRIANGLES},8);
 let mut mixed_rules=SpatialRules::default();mixed_rules.clearance=MIXED_CLEARANCE;
 let mixed_input=SpatialProblem{parts:vec![box_a,box_b,mesh],containers:vec![SpatialContainer::new(ContainerShape::Box{size:[100.,100.,100.]},2)],rules:mixed_rules};
 assert!(mixed_input.validate().is_ok());let mixed=load::Context::new(model::Model::new(mixed_input));
 let mut mesh_candidates=0;let mut mesh_conflicts=0;
 for seed in 0..16u32 {let rows=(0..24u32).map(|i|{let part=i%3;let position=[1.+f64::from((i*3+seed)%7)*0.43,1.+f64::from((i*7+seed*3)%17)*0.41,1.+f64::from((i*5+seed)%7)*0.37];Body{instance:InstanceId::new(part,i/3),stock:StockId::new(0,i%2),rotation:math::IDENTITY,position,solid:mixed.solid(part,0).clone()}}).collect();let case=Candidate{bodies:rows};assert!(case.bodies.iter().all(|body|rules::inside(&mixed.model,body)));for i in 0..case.bodies.len(){for j in i+1..case.bodies.len(){let (a,b)=(&case.bodies[i],&case.bodies[j]);if a.stock==b.stock && (!a.solid.boxy || !b.solid.boxy) && a.bounds().overlaps(&b.bounds(),mixed.gap){mesh_candidates+=1;if penalty(&mixed,a,b)>0. {mesh_conflicts+=1;}}}}assert_eq!(case.conflicts(&mixed),case.adaptive(&mixed).1);} assert!(mesh_candidates>0 && mesh_conflicts>0);
 for (size,origin,spacing,container) in EXTREMES {
  let input=SpatialProblem{parts:vec![SpatialPart::new(SpatialShape::Box{size:[size;3]},4)],containers:vec![SpatialContainer::new(ContainerShape::Box{size:[container;3]},1)],rules:SpatialRules::default()};
  assert!(input.validate().is_ok());let context=load::Context::new(model::Model::new(input));let solid=context.solid(0,0).clone();
  let bodies=(0..4).map(|i|Body{instance:InstanceId::new(0,i),stock:StockId::new(0,0),rotation:math::IDENTITY,position:[origin,origin+f64::from(i)*spacing,origin],solid:Arc::clone(&solid)}).collect();let case=Candidate{bodies};assert!(case.bodies.iter().all(|body|rules::inside(&context.model,body)));assert_eq!(case.conflicts(&context),case.adaptive(&context).1);
 }
 for n in [500,2000] {let bodies=(0..n).map(|i|Body{instance:InstanceId::new(0,i),stock:StockId::new(0,0),rotation:math::IDENTITY,position:[1.+f64::from(i)*2.,1.,1.],solid:Arc::clone(&solid)}).collect();let case=Candidate{bodies};let mut old=Vec::new();let mut new=Vec::new();for _ in 0..3{let now=std::time::Instant::now();let original=std::hint::black_box(case.conflicts(&context));old.push(now.elapsed().as_micros());let now=std::time::Instant::now();let (axis,alternate)=std::hint::black_box(case.adaptive(&context));new.push(now.elapsed().as_micros());assert_eq!(axis,0);assert_eq!(original,alternate);}old.sort();new.sort();println!("x {} {} {}",n,old[1],new[1]);}
 for n in [500,1000,2000] {
  let bodies=(0..n).map(|i|Body{instance:InstanceId::new(0,i),stock:StockId::new(0,0),rotation:math::IDENTITY,position:[1.,1.+f64::from(i)*2.,1.],solid:Arc::clone(&solid)}).collect();
  let candidate=Candidate{bodies};assert!(candidate.bodies.iter().all(|body|rules::inside(&context.model,body)));
  let mut old_times=Vec::new();let mut new_times=Vec::new();
  for _ in 0..3 {let now=std::time::Instant::now();let original=std::hint::black_box(candidate.conflicts(&context));old_times.push(now.elapsed().as_micros());let now=std::time::Instant::now();let (axis,alternate)=std::hint::black_box(candidate.adaptive(&context));new_times.push(now.elapsed().as_micros());assert_eq!(axis,1);assert_eq!(original,alternate);}
  old_times.sort();new_times.sort();println!("{} {} {}",n,old_times[1],new_times[1]);
 }
}
'''.replace('MODULES',modules).replace('INTERSECTION',json.dumps(str(intersection),ensure_ascii=False)).replace('ORIGINAL',original).replace('POSITIONS',positions).replace('EXPECTED',expected).replace('EXTREMES',extremes).replace('BOX_A','['+','.join(str(float(v)) for v in mixed['boxSizes'][0])+']').replace('BOX_B','['+','.join(str(float(v)) for v in mixed['boxSizes'][1])+']').replace('MESH_VERTICES',vec([[float(v) for v in row] for row in mixed['meshVertices']])).replace('MESH_TRIANGLES',vec(mixed['meshTriangles'])).replace('PART_CLEARANCE',str(mixed['partClearance'])).replace('MIXED_CLEARANCE',str(mixed['clearance']))
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
rust=['rustup','run','stable','rustc','--edition=2021','-O']
with tempfile.TemporaryDirectory(dir=generated) as d:
 d=Path(d); externs=[]
 for pattern in ('🏛*','🔷*'):
  manifest=next(engine.glob(pattern+'/📦*/🦀*/Cargo.toml')); raw=manifest.read_text(); name=re.search(r'^name = "([^"]+)"',raw,re.M).group(1).replace('-','_'); path=manifest.parent/re.search(r'^path = "([^"]+)"',raw,re.M).group(1); output=d/f'lib{name}.rlib'
  subprocess.run(rust+['--crate-type=rlib','--crate-name',name,'-L',f'dependency={d}',*externs,str(path),'-o',str(output)],check=True)
  externs.extend(['--extern',f'{name}={output}'])
 (d/'check.rs').write_text(source)
 subprocess.run(rust+['-Awarnings','-L',f'dependency={d}',*externs,str(d/'check.rs'),'-o',str(d/'check')],check=True)
 subprocess.run([str(d/'check')],check=True)

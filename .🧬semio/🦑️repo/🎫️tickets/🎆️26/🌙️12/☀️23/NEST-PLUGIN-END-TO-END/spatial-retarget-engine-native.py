from pathlib import Path
import sys
import subprocess
import tempfile
import re
import sqlite3
import json

root = Path('✏️s/🔌️plugins/🪺️nest/⚙️engine')
source = (root/'🧊️spatial/🎛️nester/🦀️.rs').read_text()
install = source[source.index('pub fn install_model_replacement('):source.index('pub fn model_source(')]
assert 'SpatialInstallPreparation::new' in install
replay_fixture=json.loads((root/'🧊️spatial/🧪️tests/🧫️fixtures/retarget-replay.json').read_text())
assert replay_fixture['partQuantity']==4 and replay_fixture['pinPositions']==[[20,20,20],[40,20,20]] and replay_fixture['targetSize']==[90,100,100]
carry_fixture=json.loads((Path(__file__).parent/'spatial-retarget-paid-carry.json').read_text())
program = r'''
use std::sync::Arc;
use semio_s_plugin_nest_spatial::{SpatialNester,SpatialNesterPreparation,SpatialInstallPreparation,SpatialPart,SpatialShape,SpatialContainer,ContainerShape,SpatialProblem,SpatialRules,SpatialObjective,ProblemMapping,SpatialPlacement,SpatialPose,Advance,Amendment,NestRefusal,Hold,InstanceId,StockId,math,model::{Model,RetargetModelPreparation}};
fn digest(bytes:&[u8])->u64 { bytes.iter().fold(0xcbf29ce484222325u64,|h,b|(h ^ u64::from(*b)).wrapping_mul(0x100000001b3)) }
fn main() {
 let part=SpatialPart::new(SpatialShape::Box {size:[10.;3]},4);
 let bin=SpatialContainer::new(ContainerShape::Box {size:[100.;3]},1);
 let problem=SpatialProblem {parts:vec![part],containers:vec![bin],rules:SpatialRules::default()};
 let mut catalog=problem.clone(); catalog.parts[0].quantity=2; catalog.parts.push(SpatialPart::new(SpatialShape::Box {size:[2.;3]},0)); catalog.parts.push(SpatialPart::new(SpatialShape::Box {size:[3.;3]},3));
 let expected=catalog.instances().collect::<Vec<_>>();
 let mut enumeration=RetargetModelPreparation::new(catalog,None::<&Model>); assert!(!enumeration.advance(0));
 let mut previous=0; loop {let done=enumeration.advance(1); let (progress,total)=enumeration.progress(); assert!(progress>=previous && progress<=previous+1 && progress<=total);previous=progress;if done {assert_eq!(progress,total);break;}}
 let (_,instances)=enumeration.finish().unwrap(); assert_eq!(instances,expected);
 let mut roster=problem.clone();
 roster.parts[0].quantity=QUEUE_COPIES;
 roster.rules.search_lanes=2;
 let mut roster_current=SpatialNester::new(roster.clone(),&[],1).unwrap();
 let mut construction=SpatialNesterPreparation::new(roster.clone(),&[],1).unwrap();
 let mut before=0;
 while !construction.step(&mut || true) {
  let (completed,total)=construction.progress();
  assert_eq!(completed,before+1); assert!(completed<=total); before=completed;
 }
 assert_eq!(construction.progress(),(before,before));
 assert_eq!(construction.finish().unwrap().encode(),roster_current.encode());
 let mut roster_geometry=roster_current.prepare_model_replacement(roster.clone()).unwrap();
 while !roster_geometry.advance(13) {}
 let mut roster_stage=SpatialInstallPreparation::new(&roster_current,roster_geometry.finish().unwrap(),Arc::new(ProblemMapping::identity(1,1))).ok().unwrap();
 let before_step=roster_current.encode();
 let best=roster_current.best().placements.clone();
 assert_eq!(roster_current.step(&mut || true),Advance::Working);
 assert_ne!(roster_current.encode(),before_step);
 assert_eq!(roster_current.best().placements,best);
 assert!(roster_stage.is_current(&roster_current));
 let previous=roster_current.encode();
 assert!(roster_stage.progress().1>=QUEUE_COPIES as u64);
 for _ in 0..64 {
  assert!(!roster_stage.advance(&roster_current,1)); assert_eq!(roster_current.encode(),previous);
 }
 while !roster_stage.advance(&roster_current,43) {}
 assert!(roster_stage.install(&mut roster_current));
 assert_eq!(roster_current.best().unplaced.len(),QUEUE_COPIES as usize);
 let mut publishing=SpatialNester::new(problem.clone(),&[],1).unwrap();
 let mut geometry=publishing.prepare_model_replacement(problem.clone()).unwrap();
 while !geometry.advance(1) {}
 let work=SpatialInstallPreparation::new(&publishing,geometry.finish().unwrap(),Arc::new(ProblemMapping::identity(1,1))).ok().unwrap();
 assert!(publishing.best().placements.is_empty());
 for _ in 0..1000 {
  publishing.step(&mut || true);
  if !publishing.best().placements.is_empty() { break; }
  assert!(work.is_current(&publishing));
 }
 assert!(!publishing.best().placements.is_empty());
 assert!(!work.is_current(&publishing));
 let pin=SpatialPlacement {instance:InstanceId::new(0,0),stock:StockId::new(0,0),pose:SpatialPose{position:[20.;3],rotation:math::IDENTITY},hold:Hold::Pinned};
 let pin2=SpatialPlacement {instance:InstanceId::new(0,1),stock:StockId::new(0,0),pose:SpatialPose{position:[40.,20.,20.],rotation:math::IDENTITY},hold:Hold::Pinned};
 let mut nester=SpatialNester::new(problem.clone(),&[pin,pin2],1).unwrap();
 let before=nester.best().placements.clone(); assert!(!before.is_empty());
 let mut live=SpatialNester::new(problem.clone(),&[pin,pin2],1).unwrap();
 let mut oracle=SpatialNester::new(problem.clone(),&[pin,pin2],1).unwrap();
 let mut changed=problem.clone(); changed.rules.objective=SpatialObjective::SubsetSum; changed.rules.target_volume=Some(3500.0); changed.containers[0].shape=ContainerShape::Box {size:[90.,100.,100.]};
 let identity=Arc::new(ProblemMapping::identity(1,1));
 let mut geometry=live.prepare_model_replacement(changed.clone()).unwrap(); while !geometry.advance(1) {}
 let mut staged=SpatialInstallPreparation::with_exclusions(&live,geometry.finish().unwrap(),Arc::clone(&identity),vec![pin2.instance]).ok().unwrap();
 let held_before=live.encode();
 let absent=InstanceId::new(REFUSED_PART,0);
 assert_eq!(live.amend(Amendment::Pin(absent)),Err(NestRefusal::UnknownInstance(absent)));
 assert_eq!(live.amend_exclusions(&[absent],&[]),Err(NestRefusal::UnknownInstance(absent)));
 assert!(live.amend_exclusions(&[],&[]).is_ok());
 live.set_threads(1);
 let stall=live.model_source().problem.rules.stall_rounds;
 assert!(!live.retune_search_budget(Some(1),stall));
 assert!(staged.is_current(&live)); assert_eq!(live.encode(),held_before);
 let mut one_lane=changed.clone(); one_lane.rules.search_lanes=1;
 let mut carry_geometry=live.prepare_model_replacement(one_lane).unwrap(); while !carry_geometry.advance(1) {}
 let mut carry=SpatialInstallPreparation::new(&live,carry_geometry.finish().unwrap(),Arc::clone(&identity)).ok().unwrap();
 assert!(!carry.advance(&live,0));
 assert!(carry.progress().1>=CARRY_TURNS as u64);
 for step in 1..=CARRY_TURNS {
  assert!(!carry.advance(&live,1)); assert_eq!(carry.progress().0,step as u64); assert_eq!(live.encode(),held_before);
 }
 drop(carry);
 assert!(!staged.advance(&live,1)); assert_eq!(live.encode(),held_before);
 assert!(staged.owns_mapping(&identity)); assert!(!staged.owns_mapping(&Arc::new(ProblemMapping::identity(1,1))));
 while !staged.advance(&live,17) { assert_eq!(live.encode(),held_before); }
 assert!(staged.install(&mut live));
 oracle.amend_exclusions(&[pin2.instance],&[]).unwrap(); oracle.replace_problem(changed.clone(),&identity).unwrap();
 let (a,b)=(live.encode(),oracle.encode()); if a!=b { eprintln!("diffs {:?}, lengths {:?}; best {:?} / {:?}; metrics {:?} / {:?}",a.iter().zip(&b).enumerate().filter(|(_, (x,y))|x!=y).take(16).map(|(i,(x,y))|(i,x,y)).collect::<Vec<_>>(),(a.len(),b.len()),live.best().placements,oracle.best().placements,live.metrics(),oracle.metrics()); panic!("retained exclusion parity"); }
 let mut cancel=live.prepare_model_replacement(changed.clone()).unwrap(); while !cancel.advance(1) {}
 let mut pending=SpatialInstallPreparation::new(&live,cancel.finish().unwrap(),Arc::clone(&identity)).ok().unwrap();
 let before_cancel=live.encode(); assert!(!pending.advance(&live,1)); drop(pending); assert_eq!(live.encode(),before_cancel);
 let mut geometry=live.prepare_model_replacement(changed).unwrap(); while !geometry.advance(1) {}
 let mut pending=SpatialInstallPreparation::new(&live,geometry.finish().unwrap(),Arc::clone(&identity)).ok().unwrap();
 live.amend_exclusions(&[],&[pin2.instance]).unwrap();
 assert!(!pending.is_current(&live)); assert!(!pending.advance(&live,1)); assert!(pending.restart(&live));
 while !pending.advance(&live,31) {} assert!(pending.install(&mut live));
 let mut mixed=problem.clone(); mixed.parts.push(SpatialPart::new(SpatialShape::Box {size:[2.;3]},2));
 let mut remapped=mixed.clone(); remapped.parts.swap(0,1); remapped.rules.objective=SpatialObjective::SubsetSum; remapped.rules.target_volume=Some(3500.0);
 let mapping=Arc::new(ProblemMapping {parts:vec![Some(1),Some(0)],stock:vec![Some(0)]});
 let mut a=SpatialNester::new(mixed.clone(),&[pin],1).unwrap();
 let mut b=SpatialNester::new(mixed,&[pin],1).unwrap();
 let mut geometry=a.prepare_model_replacement(remapped.clone()).unwrap(); while !geometry.advance(1) {}
 let mut stage=SpatialInstallPreparation::new(&a,geometry.finish().unwrap(),Arc::clone(&mapping)).ok().unwrap();
 assert!(!stage.matches_mapping(&ProblemMapping::identity(2,1)));
 let mut turns=0; while !stage.advance(&a,5) {turns+=1; assert!(turns < 100_000);}
 assert!(turns>1); assert!(stage.install(&mut a)); b.replace_problem(remapped,&mapping).unwrap();
 assert_eq!(a.encode(),b.encode()); assert!(a.best().placements.iter().any(|row|row.instance==InstanceId::new(1,0) && row.hold==Hold::Pinned));
 let source=nester.model_source();
 let mut older=problem.clone();older.containers[0].shape=ContainerShape::Box {size:[80.,100.,100.]};
 let mut newer=problem.clone();newer.containers[0].shape=ContainerShape::Box {size:[90.,100.,100.]};
 let mut old_work=nester.prepare_model_replacement(older).unwrap();
 assert!(!old_work.advance(1)); assert!(Arc::ptr_eq(&source,&nester.model_source()));
 let mut new_work=nester.prepare_model_replacement(newer).unwrap();
 let mut turns=0; loop {turns+=1; if new_work.advance(1) {break} assert!(Arc::ptr_eq(&source,&nester.model_source())); assert!(turns<100);}
 assert!(turns>=5, "geometry and both instances must each consume a bounded turn: {turns}"); let prepared=new_work.finish().unwrap();
 assert!(nester.install_model_replacement(prepared,&ProblemMapping::identity(1,1)).is_none());
 assert_eq!(nester.best().placements,before);
 assert_eq!(nester.model_source().bins[0].volume,900000.);
 assert_eq!(digest(&nester.encode()),INSTALL_HASH);
 for _ in 0..TURNS {nester.step(&mut || true);}
 assert_eq!(digest(&nester.encode()),CONTINUED_HASH);
 assert!(!Arc::ptr_eq(&source,&nester.model_source()));
 while !old_work.advance(1) {} let stale=old_work.finish().unwrap();
 let installed=nester.model_source();
 assert!(nester.install_model_replacement(stale,&ProblemMapping::identity(1,1)).is_some());
 assert!(Arc::ptr_eq(&installed,&nester.model_source()));
}
'''.replace('INSTALL_HASH', replay_fixture['checkpointFnv64']).replace('CONTINUED_HASH', replay_fixture['continuedFnv64']).replace('CARRY_TURNS',str(carry_fixture['minimumCarryUnits'])).replace('QUEUE_COPIES',str(carry_fixture['queuedCopies'])).replace('REFUSED_PART',str(carry_fixture['refusedPart'])).replace('TURNS',str(replay_fixture['continuedTurns']))
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
assert sqlite3.connect(':memory:').execute('select ? * ? * ?', (90,100,100)).fetchone()[0] == 900000
counts = json.loads((root/'🔷️solid/🗿️model/🧪️tests/instance-preparation.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table part(id integer, quantity integer)')
db.executemany('insert into part values (?, ?)', enumerate(counts))
expected = db.execute('with recursive copies(id, copy, quantity) as (select id,0,quantity from part where quantity>0 union all select id,copy+1,quantity from copies where copy+1<quantity) select id,copy from copies order by id,copy').fetchall()
assert counts == [2,0,3] and expected == [(0,0),(0,1),(2,0),(2,1),(2,2)]
assert db.execute('with recursive queue(copy) as (select 0 union all select copy+1 from queue where copy+1 < ?) select count(*) from queue', (carry_fixture['queuedCopies'],)).fetchone()[0] == 257
epoch_cases=carry_fixture['epochChecks']
assert [row['part'] for row in epoch_cases] == [carry_fixture['refusedPart']]*2+[None,0]
db.execute('create table live_copy(part integer, copy integer, pinned integer)')
db.executemany('insert into live_copy values (0,?,?)', ((i,int(i<carry_fixture['pinned'])) for i in range(replay_fixture['partQuantity'])))
changes=[bool(db.execute("select exists(select 1 from live_copy where part=? and (?='exclude' or not pinned))", (row['part'],row['operation'])).fetchone()[0]) for row in epoch_cases]
assert changes == [row['expectedChange'] for row in epoch_cases]
if sys.argv[1:] == ['--oracle-only']:
    print('Independent stock and edit epoch fixture checks passed.')
    sys.exit(0)

with tempfile.TemporaryDirectory(dir=generated) as tmp:
    d=Path(tmp); rust=['repo','tools','exec','--light','rustup','--','run','stable','rustc','--edition=2021','-L',f'dependency={d}']; libs={}
    for folder,name in [('🏛️foundation','foundation'),('🔷️solid','solid'),('🧊️spatial/🔢️subset-sum','subset_priority'),('🧊️spatial','spatial')]:
        crate='semio_s_plugin_nest_'+name; out=d/('lib'+crate+'.rlib'); package=root/folder/'📦️packages/🦀️rust'
        src=package/re.search(r'^path = "([^"]+)"', (package/'Cargo.toml').read_text(), re.M).group(1)
        args=[x for n,l in libs.items() for x in ('--extern',f'{n}={l}')]
        subprocess.run(rust+['--crate-type=rlib','--crate-name',crate,*args,str(src),'-o',str(out)],check=True,timeout=60); libs[crate]=out
    src=d/'main.rs'; src.write_text(program); out=d/'check'
    args=[x for n,l in libs.items() for x in ('--extern',f'{n}={l}')]
    subprocess.run(rust+[str(src),*args,'-o',str(out)],check=True,timeout=30)
    subprocess.run([str(out)],check=True,timeout=20)
print('Real spatial nester retains its source while preparation yields and refuses stale installation.')

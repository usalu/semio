import {dirname,join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url)),lane=resolve('.cache/b/r/m/u/l/pf4b90/debug/build'),out=join(ticket,'🗑️generated');
const base='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership/';
const source=await Bun.file(base+'📦️producer/🦀️.rs').text();
const begin=source.indexOf('    pub fn bind_operation('),end=source.indexOf('\n    pub(super) fn has_host_port',begin);
if(begin<0||end<0)throw Error('producer binding anchor changed');
const bind=source.slice(begin,end),line='        if let Some(port)=state.host_port.as_ref(){port.bind_mounted_operation(operation)?;}\n';
if(!bind.includes(line))throw Error('mounted port binding absent');
const trait='pub trait ArtifactReservedHostPort: std::any::Any+Send+Sync {fn terminal_is_empty(&self)->bool;fn release_allocation_bytes(&self)->usize;fn bind_mounted_operation(&self,operation:semio_framework_job::Operation)->Result<(),semio_framework_value::ValueError>;}';
const prefix=`use std::sync::Arc;use semio_framework_value::{ValueError,retirement::controlled::RetainedOwnerGate};${trait}
#[path=${JSON.stringify(resolve(base+'📦️blob-pages/source.rs'))}]mod guard;
#[path=${JSON.stringify(resolve(base+'📦️blob-pages/receipt.rs'))}]mod reply;
#[path=${JSON.stringify(resolve(base+'📦️blob-pages/exchange.rs'))}]mod exchange;
struct State{operation:Option<semio_framework_job::Operation>,host_port:Option<Arc<dyn ArtifactReservedHostPort>>}
struct Producer{state:Option<Arc<RetainedOwnerGate<State>>>}
`;
const test=`use semio_framework_job::{OriginalRetirementPump,Operation,OperationId,Generation,RevisionId};use semio_framework_value::RetainedCloneGrant;
#[test]fn mounted_identity_is_not_the_original_source(){let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut pump=OriginalRetirementPump::new();let issued=pump.turn(1024,u64::MAX,||Some(0),grant).unwrap();let turn=issued.source_turn();let source=OperationId(101);let port=Arc::new(exchange::PageExchange::<()>::new(turn));let mut producer=Producer{state:Some(Arc::new(RetainedOwnerGate::new(State{operation:None,host_port:Some(port.clone())})))};let mounted=Operation::new(OperationId(7311),RevisionId(17),Generation(9),21);assert_ne!(source,mounted.operation);producer.bind_operation(mounted).unwrap();assert_eq!(port.mounted_operation(),Some(mounted));assert!(producer.bind_operation(Operation::new(OperationId(7312),RevisionId(17),Generation(9),21)).is_err());assert_eq!(port.mounted_operation(),Some(mounted));drop(producer);drop(port);drop(issued);}`;
const libs=[['semio_framework_value','semio-framework-value','8521061f396ea96a'],['semio_framework_value_control_contract','semio-framework-value-control-contract','e91c55ed8793e6ed'],['semio_framework_job','semio-framework-job','0e179a6c0c01debf']];
const args=libs.flatMap(([n,p,h])=>['--extern',n+'='+join(lane,p,h,'out','lib'+n+'-'+h+'.rmeta'),'--extern',n+'='+join(lane,p,h,'out','lib'+n+'-'+h+'.rlib')]);
const dirs=new Set();for await(const p of new Bun.Glob('**/*.{rmeta,dylib}').scan({cwd:lane,absolute:true}))dirs.add(dirname(p));
const rust=join(process.env.HOME,'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc');
for(const [name,method,expect] of [['without-bind',bind.replace(line,''),false],['with-bind',bind,true]]){
 const child=Bun.spawn([rust,'--edition=2021','--test','-Awarnings','-','-o',join(out,'mounted-port-'+name),...args,...[...dirs].flatMap(d=>['-L','dependency='+d])],{stdin:'pipe',stdout:'inherit',stderr:'inherit'});child.stdin.write(prefix+'impl Producer{'+method+'}\n'+test);child.stdin.end();if(await child.exited)process.exit(1);const run=Bun.spawn([join(out,'mounted-port-'+name)],{stdout:'inherit',stderr:'inherit'});const ok=(await run.exited)===0;if(ok!==expect)process.exit(1);
}

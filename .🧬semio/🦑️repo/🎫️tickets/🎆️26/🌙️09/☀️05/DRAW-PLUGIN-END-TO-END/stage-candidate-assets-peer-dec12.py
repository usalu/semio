"""🖼️ Compose the captured raster-owner funding contract with the paired-lane stage."""
from pathlib import Path
import hashlib,json,zipfile
p=Path(__file__).parent; g=p/'🗑️generated'; base=g/'draw-artboard-paired-lane-dec12.zip'; peer=g/'artboard-paired-current-bases-dec12.zip'
def sha(b): return hashlib.sha256(b).hexdigest()
assert sha(base.read_bytes())=='3250bda6d26fee13570b08a433d0a843f0781c4d1cf58aacc01293ba8e36476d'
assert sha(peer.read_bytes())=='7896f5b817b1ac068a59fa47a88dad8f7061aba59ae0892d08471a52d847d77e'
a='3b9564';r='13954e'
with zipfile.ZipFile(base) as z, zipfile.ZipFile(peer) as q:
 data={n:z.read(n) for n in z.namelist()}; peers={k:next(n for n in q.namelist() if n.startswith('peer/'+k)) for k in (a,r)}
 for n in peers.values(): assert sha(q.read(n))==n.split('/')[-1]
 paths={k:next(n for n in data if k in n and n.endswith('.rs')) for k in ('candidate-assets','candidate-raster')}
 assets=data[paths['candidate-assets']].decode(); raster=data[paths['candidate-raster']].decode()
 assert sha(assets.encode())=='33499f120f0a63a540bebc30e8c5a1e41a738b181e3c39cc05205f31f8165c88'
 assert sha(raster.encode())=='24d6e268efbc0233847ed730dc97d35cfe2d053ad85327a0807748b219d0c3ed'
 old='if cx.should_yield(){return Ok(false)}';new='if cx.is_cancelled()||cx.should_yield(){return Ok(false)}';assert assets.count(old)==1;assets=assets.replace(old,new)
 old='if !source.matches(source)||build==0';new='if source.instance==0||build==0';assert raster.count(old)==1;raster=raster.replace(old,new)
 old="""  if cx.should_yield()||cx.fuel_remaining()==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let body=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096);let grant=cx.retained_grant();
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|self.advance(source,build,plan,body,effect))?else{return Ok(RetainedCloneStep::Progress(Default::default()))};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
  let step=result.map_err(|error|semio_framework_job::OriginalTurnFailure::debit_original(error,cx))?;
  cx.consume_retained(step.progress())?;Ok(step)"""
 new="""  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if !self.current(source,build,plan){return Err(fault().into())}
  let body=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096).max(1);
  if !cx.admit_work_step(self.demands(body)?)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let grant=cx.retained_grant();
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|self.advance(source,build,plan,body,effect))?else{return Ok(RetainedCloneStep::Progress(Default::default()))};
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:performed})"""
 assert raster.count(old)==1;raster=raster.replace(old,new)
 tests=q.read(peers[a]).decode().split("#[cfg(test)]\nmod tests{",1)[1]
 tests="#[cfg(test)]\nmod tests{"+tests
 tests=tests.replace(" use super::*;", " use super::*;\n use super::super::*;",1)
 tests=tests.replace("|cx|stage.advance(identity,9,&plan,cx)","|cx|stage.advance(identity,9,&plan,cx).map(|_|())")
 tests=tests.replace("let uri = &values[0].uri;\n  let actual = (0..uri.text_chunk_count()).flat_map(|index| uri.text_chunk(index).unwrap().bytes());\n  assert!(actual.eq(expected.iter().copied()));", "let uri = &values[0].uri;\n  assert!(uri.matches_asset(identity,0,&plan.assets[0]));\n  assert_eq!(uri.bytes(identity,0).unwrap().retained_bytes().contiguous_at(0).unwrap(),expected);")
 tests=tests.replace("  use semio_framework_value::paged::Utf8Text;\n","")
 assert 'candidate_assets_cancel_and_reject_same_id_replacement' in tests and 'contiguous_at(0)' in tests
 assets+='\n'+tests
 data[paths['candidate-assets']]=assets.encode();data[paths['candidate-raster']]=raster.encode();meta=json.loads(data['stage.json']);meta['id']='draw-candidate-assets-peer-funded-dec12'
 for k,h in [('candidate-assets',peers[a].split('/')[-1]),('candidate-raster',peers[r].split('/')[-1])]: meta['bases'][paths[k].removeprefix('tree/')]=h
 data['stage.json']=(json.dumps(meta,ensure_ascii=False,indent=2)+'\n').encode();out=g/'draw-candidate-assets-peer-funded-dec12.zip'
 with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:
  for n,b in data.items():z.writestr(n,b)
 print('archive',sha(out.read_bytes()))
 for k in paths:print(k,sha(data[paths[k]]),'peer',meta['bases'][paths[k].removeprefix('tree/')])

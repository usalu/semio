import sys,shutil,pathlib
L,S=map(pathlib.Path,sys.argv[1:3])
def load(rel):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    return S/'b'/rel,(L/rel).read_text()
def rep(t,a,b):
    assert t.count(a)==1,(a[:80],t.count(a));return t.replace(a,b)
p,t=load('🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs')
t=rep(t,'/// 🧪️ Like [`receive_to_completion`], offering each turn `batch` Work','''/// 🧪️ Receives as a document load does: every turn lends the scope exactly what the hydration step
/// quotes (the cursor's own items, depth and Work, and half of the turn's bytes up to a 64 KiB page) and
/// calls `step_batched`, so a wrong quote stalls here as it stalls a load. Returns the turns spent.
pub fn receive_as_hydration<M:OpBinaryReceiving>(source:&[u8],range:(usize,usize),stock:ReceivingStock)->Result<(M,usize),OriginalReceivingPrimary>{receive_quoted::<M>(source,range,stock,0,true,&mut |_|true)}
/// 🧪️ Like [`receive_to_completion`], offering each turn `batch` Work''')
t=rep(t,'pub fn receive_in_turns<M:OpBinaryReceiving>(source:&[u8],range:(usize,usize),mut stock:ReceivingStock,batch:u64,proceed:&mut dyn FnMut(usize)->bool)->Result<(M,usize),OriginalReceivingPrimary>{\n',
'''pub fn receive_in_turns<M:OpBinaryReceiving>(source:&[u8],range:(usize,usize),stock:ReceivingStock,batch:u64,proceed:&mut dyn FnMut(usize)->bool)->Result<(M,usize),OriginalReceivingPrimary>{receive_quoted::<M>(source,range,stock,batch,false,proceed)}
fn receive_quoted<M:OpBinaryReceiving>(source:&[u8],range:(usize,usize),mut stock:ReceivingStock,batch:u64,hydration:bool,proceed:&mut dyn FnMut(usize)->bool)->Result<(M,usize),OriginalReceivingPrimary>{
''')
t=rep(t,'  turns.set(turns.get()+1);\n','''  let mut batch=batch;
  if hydration{
   const PAGE:usize=65_536;
   let demand=match cursor.demands(source,body){Ok(demand)=>demand,Err(error)=>{failure=Some(error.into());break}};
   let page=|left:usize,needed:usize|(left/2).min(PAGE).max(needed);
   batch=requested.max((stock.fuel/2).min(PAGE as u64));
   grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:page(grant.maximum_copy_bytes,demand.copy_bytes),maximum_capacity_bytes:page(grant.maximum_capacity_bytes,demand.capacity_bytes),maximum_release_bytes:page(grant.maximum_release_bytes,demand.release_bytes),maximum_depth:demand.depth};
  }
  turns.set(turns.get()+1);
''')
p.write_text(t)
p,t=load('✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs')
p.write_text(t.rstrip('\n')+'''

/// ⚖️ An added image loads through the cursor a plugin uses, quoted as the document load quotes it, in
/// turns that grow with 64 KiB pages and not with bytes, and arrives equal to the authored one.
#[test]
fn an_added_image_loads_in_page_runs_as_hydration_quotes_it() {
    use semio_os_kernel::{original_receiving::{ReceivingStock,receive_as_hydration},OpBinary};
    use semio_s_artifact_raster_raster_mutations::text::raster_mutation_to_dsl;

    let stock=ReceivingStock {
        stock:semio_framework_value::RetainedCloneGrant {maximum_items:1<<30,maximum_copy_bytes:1<<40,maximum_capacity_bytes:1<<40,maximum_release_bytes:1<<40,maximum_depth:128},
        quantum:semio_framework_value::RetainedCloneGrant {maximum_items:4096,maximum_copy_bytes:1<<18,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128},
        fuel:1<<40,
    };
    for side in [128u32,1000,2048] {
        let pixels=(0..side as usize*side as usize*4).map(|index|(index*31+7) as u8).collect::<Vec<_>>();
        let pages=pixels.len().div_ceil(65_536);
        let expected=RasterMutation::AddLayerAsset(add_layer_asset::AddLayerAsset {
            asset_id:"load-law".into(),asset:raster_fixture_payload(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side,side,pixels)),
        });
        let original=raster_mutation_to_dsl(&expected);
        let source=original.encode_op().expect("authored Raster binary");
        let (received,turns)=receive_as_hydration::<RasterMutation>(&source,(0,source.len()),stock)
            .unwrap_or_else(|error|panic!("{side}x{side}: {}",error.message()));
        println!("LOAD {side}x{side} turns={turns} pages={pages}");
        assert!(turns<=2*pages+400,"{side}x{side} takes {turns} turns for {pages} pages");
        assert_eq!(received,expected);
        for value in [received,expected] {retire_raster_value_cold(value).expect("retire loaded Raster image");}
        retire_raster_value_cold(original).expect("retire authored Raster image");
    }
}
''')

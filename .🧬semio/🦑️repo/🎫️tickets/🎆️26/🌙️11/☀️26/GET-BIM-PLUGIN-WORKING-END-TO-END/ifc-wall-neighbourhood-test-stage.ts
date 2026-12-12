import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"q7"), out=join(gen,"q9"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!=="c0452f117e9b3a128c6fb7a4cc5e13abeeee9ab04a26b6b17d576038985eb6da"||sha(patch)!==desc.patchSha256)throw Error("q7 changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("q4 postimage changed: "+r.path);
const file="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🧪️tests/🔬️unit/🦀️.rs";
let source=Buffer.from(images.get(file)!).toString("utf8");
const marker="#[semio_framework_async_macros::async_test]\nasync fn the_language_agnostic_cases_are_reproduced() {";
if(source.split(marker).length!==2)throw Error("test anchor");
const addition=`
#[semio_framework_async_macros::async_test]
async fn issued_original_wall_neighbourhood_matches_house_and_cancels() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, RetainedCloneProgress};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_os_kernel::os_store::{SnapshotReadRegistryHandle, snapshot_read::{SnapshotRead, SnapshotReadRegistryAliasRetirement, snapshot_registry_alias_demands, snapshot_registry_alias_close_step}};
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{OriginalWallBands, OriginalWallNeighbourhood};
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::joins::{touching, neighbourhood};
    use std::sync::Arc;

    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 128 };
    let grant = RetainedCloneGrant { maximum_copy_bytes: 1 << 16, ..stock };
    for cancel_during_build in [false, true] {
        let snapshot = Arc::new(house());
        let (target, (id, wall)) = snapshot.walls.iter().enumerate().find(|(_, (id, _))| id.as_str() == "w-ground-south").expect("known House target");
        let graph = touching(&storey_bands(snapshot.as_ref(), &wall.storey));
        let direct = graph.get(id.as_str()).expect("target has direct contacts");
        let expected = neighbourhood(&graph, id.as_str());
        assert!(direct.contains("w-ground-east"), "House direct contact");
        assert!(expected.contains("w-ground-arc") && !direct.contains("w-ground-arc"), "House two-hop witness");
        let registry = SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(1, [7; 32]));
        let lease = registry.try_issue(snapshot.clone()).unwrap_or_else(|_| panic!("issuer refused original snapshot"));
        let read = SnapshotRead::new(snapshot.clone(), lease);
        let (_, lease_index, lease_generation) = read.lease_identity().expect("issued lease identity");
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), stock, || Some(1), 1000, 1 << 24);
        let mut bands = OriginalWallBands::default();
        let mut bands_ready = false;
        for _ in 0..100_000 {
            match caller.turn(grant, |cx| Ok(bands.step(&read, [7; 32], cx))).expect("original wall band turn") {
                Ok(true) => { bands_ready = true; break; }
                Ok(false) => {}
                Err(error) => panic!("issued House bands refused: {error:?}"),
            }
        }
        assert!(bands_ready, "funded House bands complete");
        let mut neighbours = OriginalWallNeighbourhood::default();
        let mut finished = false;
        let mut cancelled = false;
        for turn in 0..100_000 {
            if cancel_during_build && turn == 12 { caller.cancel().cancel().await; }
            let result = caller.turn(grant, |cx| Ok(neighbours.step(&bands, &read, target, cx))).expect("original neighbourhood turn");
            match result {
                Ok(true) => { finished = true; break; }
                Ok(false) => {}
                Err(semio_os_kernel::InferenceWorkFailure::Driver(semio_os_kernel::InferenceError::Cancelled)) if cancel_during_build && turn >= 12 => { cancelled = true; break; }
                Err(error) => panic!("issued House neighbourhood refused: {error:?}"),
            }
        }
        assert_eq!((finished, cancelled), (!cancel_during_build, cancel_during_build));
        if finished {
            for (ordinal, (wall_id, _)) in snapshot.walls.iter().enumerate() {
                assert_eq!(neighbours.includes(&read, ordinal), Some(expected.contains(wall_id.as_str())), "neighbour row {ordinal}");
            }
            assert!(neighbours.includes(&read, snapshot.walls.len()).is_none(), "unpublished ordinal stays distinct");
        }
        for _ in 0..(1 << 18) {
            if neighbours.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| Ok(neighbours.close_step(cx))).expect("original neighbourhood close turn").expect("funded neighbourhood retirement");
        }
        assert!(neighbours.terminal_is_empty(), "neighbourhood loans close");
        for _ in 0..(1 << 18) {
            if bands.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| Ok(bands.close_step(cx))).expect("original band close turn").expect("funded band retirement");
        }
        assert!(bands.terminal_is_empty(), "band rows and source custody close");
        let mut read_owner = ControlledRetirement::retain(read);
        for _ in 0..(1 << 18) {
            if read_owner.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| {
                let bytes = cx.retained_grant().maximum_copy_bytes;
                let demand = read_owner.selected_demand(bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| read_owner.step(bytes, effect))
            }).expect("funded snapshot-read retirement");
        }
        assert!(read_owner.terminal_is_empty(), "issued read closes");
        if registry.contains(lease_index, lease_generation) {
            caller.turn(stock, |cx| {
                drop(registry.try_take(lease_index, lease_generation)?);
                cx.consume_retained(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: std::mem::size_of::<Arc<dyn std::any::Any + Send + Sync>>(), ..Default::default()
                })?;
                cx.consume_fuel(1);
                Ok(())
            }).expect("issuer takes the returned read");
        }
        assert!(registry.terminal_is_empty(), "issuer has no leased reads");
        let mut issuer = Some(SnapshotReadRegistryAliasRetirement::new(registry));
        while issuer.is_some() {
            caller.retirement_turn(stock, |cx| {
                let demand = snapshot_registry_alias_demands(&issuer)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| snapshot_registry_alias_close_step(&mut issuer, effect))
            }).expect("funded issuer closure");
        }
        caller.retire(stock);
    }
}
`;
source=source.replace(marker,addition+"\n"+marker);
const old=Buffer.from(before.get(file)!).toString("utf8");if(!old.endsWith("\n")||!source.endsWith("\n")||old.includes("\r")||source.includes("\r"))throw Error("line endings");
const x=old.slice(0,-1).split("\n"),y=source.slice(0,-1).split("\n");
const sec=`diff --git a/${file} b/${file}\n--- a/${file}\n+++ b/${file}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("");
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>part.startsWith(`diff --git a/${file} b/${file}\n`)?(count++,sec):part).join("");
if(count!==1)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(r.path!==file&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,fixture:files.find((r:{path:string})=>r.path===file),verified:true}));

import assert from "node:assert/strict";
import {resolve} from "node:path";
const dir=import.meta.dir, fixture=await Bun.file(dir+"/dado-contract.json").json();
const output=dir+"/🗑️generated", source=output+"/dado-native-check.rs", binary=output+"/dado-native-check";
const num=n=>Number.isInteger(n)?n+".0":String(n), array=a=>"["+a.map(x=>Array.isArray(x)?array(x):num(x)).join(",")+"]";
const [lo,hi]=fixture.stock, tool=fixture.tool;
const typedTool="DadoTool{radius:"+num(tool.radius)+",width:"+num(tool.width)+",exposure:"+num(tool.exposure)+",remaining_web:"+num(tool.remainingWeb)+",travel:"+num(tool.travel)+"}";
const from=(id,feed,fence,material)=>"("+JSON.stringify(id)+","+array(feed)+","+num(fence)+","+(material===fixture.material)+","+fixture.expected.accepted.includes(id)+")";
const cases="["+fixture.tests.map(row=>from(row.id,row.feed,row.fence,row.material)).join(",")+"]";
const rust=`#[path = "${resolve(dir+"/dado-planner.rs")}"]
mod dado;
use dado::{DadoPass,DadoTool,plan_dado};
#[test]
fn matches_workshop_cases(){
    for (id,feed,fence,timber,accepts) in ${cases} {
        let plan=plan_dado(${array([lo,hi])},timber,${typedTool},DadoPass{feed,fence},1e-8);
        assert_eq!(plan.is_some(),accepts,"{id}");
        if let Some(plan)=plan {
            assert!((plan.approach-${num(fixture.expected.bottomHalfChord)}).abs()<1e-12);
            assert!((plan.removed_volume-${num(fixture.expected.removedVolume)}).abs()<1e-12);
            assert_eq!(plan.groove[0][2],0.0);
            assert_eq!(plan.blade_centers[0][0],feed[0]);
        }
    }
}
`;
const write=await Bun.write(source,rust);
assert(write>0);
const build=Bun.spawn(["repo","capacity","run","--memory=768","--","rustup","run","nightly-2026-07-20","rustc","--edition=2024","--test",source,"-o",binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(await build.exited,0);
const run=Bun.spawn([binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(await run.exited,0);

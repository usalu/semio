import assert from "node:assert/strict";
import {resolve} from "node:path";
const dir=import.meta.dir, output=dir+"/🗑️generated";
const f=await Bun.file(dir+"/plunge-groove-contract.json").json();
const source=output+"/plunge-native-check.rs", binary=output+"/plunge-native-check";
const n=value=>Number.isInteger(value)?value+".0":String(value);
const a=values=>"["+values.map(v=>Array.isArray(v)?a(v):n(v)).join(",")+"]";
const tool=`PlungeTool{radius:${n(f.tool.radius)},kerf:${n(f.tool.kerf)},depth:${n(f.tool.depth)},min_web:${n(f.tool.minWeb)},travel:${n(f.tool.travel)}}`;
const cases="["+f.tests.map(row=>"("+JSON.stringify(row.id)+","+a([row.start,row.end])+","+row.timber+","+f.expected.fits.includes(row.id)+")").join(",")+"]";
await Bun.write(source,`#[path = "${resolve(dir+"/plunge-groove-planner.rs")}"]
mod plunge_groove;
use plunge_groove::{PlungeTool,plan_plunge_groove};
#[test]
fn matches_the_neutral_plunge_cases(){
    for (id,picks,timber,fits) in ${cases} {
        let plan=plan_plunge_groove(${a(f.stock)},timber,${tool},picks,1e-8);
        assert_eq!(plan.is_some(),fits,"{id}");
        if let Some(plan)=plan {
            assert!((plan.chord-${n(f.expected.chord)}).abs()<1e-12);
            assert!((plan.removed_volume-${n(f.expected.removedVolume)}).abs()<1e-12);
            assert_eq!(plan.centers[0][0],picks[0][0]);
            assert_eq!(plan.centers[1][1],picks[1][1]);
            assert!(plan.footprint.iter().all(|p| p[0]>0.0&&p[1]>0.0));
        }
    }
}
`);
const build=Bun.spawn(["repo","capacity","run","--memory=768","--","rustup","run","nightly-2026-07-20","rustc","--edition=2024","--test",source,"-o",binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(await build.exited,0);
const run=Bun.spawn([binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(await run.exited,0);

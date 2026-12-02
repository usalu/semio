import { spawnSync } from 'node:child_process';
const root='/Users/ueli/Documents/semio/.cache/b/r/m/u/l/pa695ab/prototype/build';
const snapshot='/Users/ueli/.l/3f08/s/repo-3/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store';
const cases=[
 [`${root}/semio-os-store-one-item-batch/e1e4f0027d27862c/out/mutation_apply-e1e4f0027d27862c`,`${snapshot}/📬️one-item-owners/📦️packages/🦀️rust`,'mutation_apply_inverse_cancellation_uses_original_factory'],
 [`${root}/semio-os-store-replay-operation/2bd8428e968f1473/out/semio_os_store_replay_operation-2bd8428e968f1473`,`${snapshot}/🔁️replay/🎮️operation/📦️packages/🦀️rust`,'original_mutation_source_chains_actions_under_a_wide_grant'],
];
let failed=false;
for(const [binary,manifest,test] of cases){
 process.stdout.write(`Running ${test}\n`);
 const result=spawnSync(binary,[test,'--test-threads=1','--nocapture'],{stdio:'inherit',env:{...process.env,RUST_MIN_STACK:'67108864',CARGO_MANIFEST_DIR:manifest}});
 if(result.status!==0)failed=true;
}
process.exit(failed?1:0);

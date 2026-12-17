import {boundary} from "./stage-wood-nail-gun-boundary.mjs";
import {helpers} from "./stage-wood-nail-gun-replay-adapter.mjs";
import {nativeLaw} from "./stage-wood-nail-gun-boundary-law.mjs";
import {replayLaw} from "./stage-wood-nail-gun-replay-law.mjs";
import {plannedEdits} from "./stage-wood-nail-gun-replay.mjs";
for (const [label,source] of [["boundary",boundary],["adapter",helpers],["boundary law",nativeLaw],["replay law",replayLaw],["evaluator",plannedEdits[0][2]]]) {
 const result=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});
 if(result.exitCode!==0) throw Error(label+" "+result.stderr.toString());
 console.log(label+" parses");
}

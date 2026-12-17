import {healDirectV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs";
const store="/Users/Shared/semio-store";
for(const peer of process.argv.slice(2))console.log(peer,healDirectV1(store,peer,"heal-g1-server",Date.now(),`${peer}: retired by the operator for stale-base-write, now on publish level 3 and drained; receive-only rebaseline before the retirement is lifted.`,undefined,"rebaseline"));

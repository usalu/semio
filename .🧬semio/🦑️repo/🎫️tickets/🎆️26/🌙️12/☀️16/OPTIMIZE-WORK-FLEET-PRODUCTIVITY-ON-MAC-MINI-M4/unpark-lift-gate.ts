import {unparkV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🅿️park/🟦️.ts";
for(const origin of process.argv.slice(2))console.log(origin,JSON.stringify(await unparkV1("/Users/Shared/semio-store",origin)));

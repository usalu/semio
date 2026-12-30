import {plugin} from "bun";
import {resolve,dirname} from "node:path";
const root=resolve(import.meta.dirname,"../../../../../../.."),owner=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🧭️ownership/🟦️.ts"),stage=resolve(import.meta.dirname,"🗑️generated/ny/tree",owner.slice(root.length+1));
plugin({name:"held-owner",setup(build){build.onResolve({filter:/🟦️\.ts$/u},args=>args.path.endsWith("🦀️rust-change/🧭️ownership/🟦️.ts")?{path:owner,namespace:"held-owner"}:undefined);build.onResolve({filter:/^\.\.?\//,namespace:"held-owner"},args=>({path:resolve(dirname(owner),args.path)}));build.onLoad({filter:/.*/,namespace:"held-owner"},async()=>({contents:await Bun.file(stage).text(),loader:"ts",resolveDir:dirname(owner)}))}});

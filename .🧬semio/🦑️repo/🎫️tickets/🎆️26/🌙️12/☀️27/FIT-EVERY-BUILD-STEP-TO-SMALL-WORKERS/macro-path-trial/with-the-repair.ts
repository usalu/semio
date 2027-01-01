import {unwrittenOutDirectoryEnvironmentV1} from "/Users/ueli/.local/share/semio/a-macro-holds-no-lane-path-stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🫥️unwritten/🟦️.ts";
import {runUnitCacheMainV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts";
import {exitWithStatusOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏁️exit/🟦️.ts";
const environment={...unwrittenOutDirectoryEnvironmentV1(process.env)} as NodeJS.ProcessEnv;
for(const name of Object.keys(environment))process.env[name]=environment[name];
exitWithStatusOfV1(()=>runUnitCacheMainV1(process.argv.slice(2),environment,process.cwd()));

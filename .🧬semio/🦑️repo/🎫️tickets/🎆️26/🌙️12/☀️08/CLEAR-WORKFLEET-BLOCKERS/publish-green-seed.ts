import {fleetFetchContextV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {greenInstalledV1,publishGreenRepoReleaseV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
import {homedir} from "node:os";
const root="/Users/ueli/Documents/semio",active=greenInstalledV1(homedir())!;
console.log(active);
console.log(await publishGreenRepoReleaseV1({binary:root+"/.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo",context:fleetFetchContextV1(process.env,root),generation:active.generation}));

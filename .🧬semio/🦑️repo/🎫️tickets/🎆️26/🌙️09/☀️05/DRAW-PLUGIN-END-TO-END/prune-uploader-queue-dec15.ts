import {fleetRemoteEnvironmentV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import {drainUploadsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts";
import {readGateV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🚧️gate/🟦️.ts";
import {readdirSync} from "node:fs";
const workspace=process.cwd(),root=workspace+"/.cache/b/r/m/u",spool=root+"/fl/up",count=()=>readdirSync(spool).filter(name=>name.endsWith(".json")).length;
const environment={...process.env,...fleetRemoteEnvironmentV1(process.env,workspace),SEMIO_UNIT_CACHE_WORKSPACE_ROOT:workspace};
console.log("before",count());
for(let pass=1;pass<=3;pass++){console.log("pass",pass,JSON.stringify(await drainUploadsV1(root,environment,{idleMilliseconds:0})),"queue",count());}
console.log("gate",JSON.stringify(readGateV1(root)));

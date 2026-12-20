import {resolveRemoteCacheV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const workspace="/Users/ueli/Documents/semio",cache=resolveRemoteCacheV1({...process.env,SEMIO_WORKSPACE_ROOT:workspace} as never,{root:workspace});
console.log(cache!.contract.endpoint,cache!.contract.instance);

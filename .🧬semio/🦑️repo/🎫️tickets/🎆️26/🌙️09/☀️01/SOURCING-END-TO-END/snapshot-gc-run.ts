import {snapshotPruneOrphansV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import {homedir} from "node:os";import {join} from "node:path";
const start=Date.now(),gone=snapshotPruneOrphansV1(join(homedir(),".l"),Date.now());
console.log(JSON.stringify({removed:gone.length,names:gone,seconds:(Date.now()-start)/1000}));

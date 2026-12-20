import {mkdir,writeFile,rename,readFile,rm} from "node:fs/promises";
import {join,dirname} from "node:path";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";

const root=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","health-race"),file=join(root,"health.json"),temporary=join(root,"health.json."+process.pid+".tmp");
await rm(root,{recursive:true,force:true});await mkdir(root,{recursive:true});
await writeFile(temporary,JSON.stringify({wallMs:1,source:"heartbeat"}));
await writeFile(temporary,JSON.stringify({wallMs:2,source:"main"}));
await rename(temporary,file);
let failure;try{await rename(temporary,file);}catch(error){failure=error.code;}
assert.equal(failure,"ENOENT");
await writeFile(temporary,JSON.stringify({wallMs:1,source:"heartbeat"}));
await rename(temporary,file);
assert.equal(JSON.parse(await readFile(file,"utf8")).wallMs,1);
console.log("PID-only temporary path collides; a stale publication can replace newer state");

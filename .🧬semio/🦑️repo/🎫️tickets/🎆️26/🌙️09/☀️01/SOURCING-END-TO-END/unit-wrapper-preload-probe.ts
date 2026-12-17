import fs from "node:fs";
import {syncBuiltinESMExports} from "node:module";
const original=fs.readFileSync;
fs.readFileSync=(...args:Parameters<typeof fs.readFileSync>)=>{process.stderr.write("preflight-read\n");return original(...args);};
syncBuiltinESMExports();

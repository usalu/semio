import Ajv2020 from "ajv/dist/2020.js";
import fs from "graceful-fs";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve,dirname,join,basename} from "node:path";
const workspace=process.cwd();
const src=resolve(process.argv[2]);
const read=path=>JSON.parse(fs.readFileSync(path,"utf8"));
const marker=read(join(src,".snapshot.json"));
assert.equal(fs.realpathSync(marker.origin),fs.realpathSync(workspace));
assert.equal(createHash("sha256").update(fs.readFileSync(join(src,".snapshot.rows"))).digest("hex"),marker.digest);
const def=read(join(src,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json")).$defs.Protocol.const;
const install=read(join(src,def.managed.sourceSchema));
const protocol=install.$defs.SourceNamespaceClassificationProtocol.const;
const endpoint=join(workspace,protocol.rootEndpoint),target=fs.realpathSync(endpoint),generation=dirname(target);
const receipt=read(join(generation,protocol.receiptName));
const validator=new Ajv2020({strict:false}).compile(install.$defs.SourceOwnerReady);
const equivalent=(x,y)=>x===y||fs.realpathSync(x)===fs.realpathSync(y);
const sourcePath=path=>process.platform==="win32"?resolve(path).toLowerCase():resolve(path);
const required=receipt.bindings.filter(row=>sourcePath(row.sourceDirectory)===sourcePath(endpoint));
console.log(JSON.stringify({version:1,source:marker.digest,readyShape:validator(receipt),errors:validator.errors,
  generationPrefix:receipt.generation.startsWith(basename(generation)),scope:receipt.scope,
  endpoint:basename(target)===def.directory,bound:required.length===1&&equivalent(required[0].targetDirectory,target)}));

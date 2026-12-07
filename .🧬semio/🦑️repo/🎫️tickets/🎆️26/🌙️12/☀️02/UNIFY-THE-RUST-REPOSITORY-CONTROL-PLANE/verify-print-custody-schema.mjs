import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const [schemaFile, ajv] = process.argv.slice(2);
const schema = JSON.parse(readFileSync(schemaFile, "utf8"));
const { default: Ajv } = await import(pathToFileURL(ajv).href);
const compiler = new Ajv({ strict: false });
const [ready, terminal] = ["CustodyReady", "CustodyTerminal"].map(kind => compiler.compile({
  $defs: schema.$defs, $ref: "#/$defs/" + kind
}));
const token = "1".repeat(32);
const accepted = {version:1,kind:"ready",token,program:"/tools/tectonic",directory:"/print/scratch",
  temporary:Object.fromEntries(["TMPDIR","TMP","TEMP","SEMIO_DIAGNOSTIC_DIRECTORY"].map(key=>[key,"/print/scratch"]))};
assert.equal(ready(accepted), true);
assert.equal(ready({...accepted,token:"unexpected"}), false);
assert.equal(ready({...accepted,issuer:"foreign"}), false);
assert.equal(ready({...accepted,temporary:{...accepted.temporary,PATH:"/outside"}}), false);
assert.equal(ready({...accepted,program:"/".repeat(257)}), false);
assert.equal(terminal({version:1,kind:"release",token}), true);
assert.equal(terminal({version:1,kind:"settled",token}), true);
assert.equal(terminal({version:1,kind:"settled",token,result:true}), false);
console.log("8 Print custody wire vectors passed");

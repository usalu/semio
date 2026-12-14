import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
const root = join(import.meta.dir, "🗑️generated/official-metadata-1839");
const files = [0,1,2].map(n => JSON.parse(readFileSync(join(root, n + ".json"), "utf8")));
const schema = files[0], validate = new Ajv({strict:false}).compile({...schema.$defs.PlaygroundRequest,$defs:schema.$defs});
const db = new Database(":memory:");
for (const [renderer,profile,sourceCut,digest,serve,pin,expected] of [["react","prototype",true,true,false,false,1],["wgpu","prototype",true,true,false,false,0],["react","prototype",true,true,true,false,0],["react","prototype",true,true,false,true,0]]) {
 const request:any = {variant:"stdio-pdf-1-7",renderer,profile,sourceCut,...digest?{sourceCutDigest:"a".repeat(64)}:{},...serve?{serveExisting:true}:{},...pin?{publishedEmitter:{version:1,mode:"prototype",platform:"darwin",binarySha256:"a".repeat(64),receiptSha256:"b".repeat(64),indexSha256:"c".repeat(64)}}:{}};
 const oracle = db.query("select ?1 = \"react\" and ?2 = \"prototype\" and ?3 and ?4 and not ?5 and not ?6 accepted").get(renderer,profile,sourceCut,digest,serve,pin) as any;
 if(Number(validate(request)) !== expected || oracle.accepted !== expected) throw Error(JSON.stringify({request,errors:validate.errors,oracle,expected}));
}
if(!files[1].definitions.Policy.const.variants.includes("stdio-pdf-1-7") || !files[2].definitions.Protocol.const.preparedVariants.includes("stdio-pdf-1-7")) throw Error("missing selection");
db.close(); console.log("four schema cases and two prepared selections passed");

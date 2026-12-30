import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const [bundleArgument, pin] = process.argv.slice(2);
assert.ok(bundleArgument);
assert.match(pin ?? "", /^[0-9a-f]{64}$/u);
const bundle = resolve(bundleArgument);
assert.equal(createHash("sha256").update(await readFile(bundle)).digest("hex"), pin);

interface Reply {
 kind: string;
 phase?: string;
 completed?: number;
 total?: number;
 state?: {revision:string};
 file?: Blob;
 revision?: string;
 eligible?: boolean;
 value?: string;
 change?: {kind:string;value:string};
}
interface Measurement {
 response: Reply;
 elapsedMs: number;
 progress: number;
 firstProgressMs?: number;
}
function exchange(worker: Worker, input: object, accepted: string): Promise<Measurement> {
 return new Promise((resolveReply,reject) => {
  const started = performance.now();
  let progress = 0, firstProgressMs: number | undefined;
  const timer = setTimeout(()=>reject(Error("Timed out waiting for "+accepted)),30000);
  worker.onerror = event => {clearTimeout(timer);reject(Error(event.message));};
  worker.onmessage = ({data}:{data:Reply}) => {
   if (data.kind === "progress") { progress++; firstProgressMs ??= performance.now()-started; return; }
   clearTimeout(timer);
   if (data.kind !== accepted) { reject(Error(JSON.stringify(data,(_,value) => typeof value === "bigint" ? value.toString() : value))); return; }
   resolveReply({response:data,elapsedMs:performance.now()-started,progress,firstProgressMs});
  };
  worker.postMessage(input);
 });
}

const editions = ["IFC4","IFC2X3"] as const;
for (const edition of editions) {
 const base = await makeFixture(edition);
 const product = edition === "IFC4" ? 30n : 17n;
 const ids = { product,set:9002n,relation:9003n,property:9001n };
 const baseCount = base.match(/^#[0-9]+=.*/gmu)?.length ?? 0;
 assert.ok(baseCount > 0);
 for (const entityCount of [baseCount,16384,65536]) {
  const records = Array.from({length:entityCount-baseCount},(_,index) => "#"+(20000+index)+"=IFCPROPERTYSINGLEVALUE('Benchmark',$,IFCLABEL('Unattached'),$);\n").join("");
  const end = base.lastIndexOf("ENDSEC;");
  const source = base.slice(0,end)+records+base.slice(end);
  const bytes = new Blob([source]);
  const worker = new Worker(bundle,{type:"module"});
  try {
   const opened = await exchange(worker,{kind:"open",edition,source:bytes,preview:false,replay:[]},"opened");
   const revision = opened.response.state?.revision;
   assert.ok(revision);
   const read = await exchange(worker,{kind:"properties",revision,requestId:"inspection",product},"properties");
   const eligibility = await exchange(worker,{kind:"property-eligibility",revision,requestId:"eligibility",...ids},"property-eligibility");
   assert.equal(eligibility.response.eligible,true);
   assert.equal(eligibility.response.value,"Reference A");
   const edit = await exchange(worker,{kind:"edit",revision,edit:{kind:"setPrivateLabel",...ids,value:"Measured"}},"edited");
   assert.equal(edit.response.change?.value,"Measured");
   const nextRevision = edit.response.state?.revision;
   assert.ok(nextRevision && nextRevision !== revision);
   const save = await exchange(worker,{kind:"export",revision:nextRevision},"exported");
   assert.equal(await save.response.file?.text(), source.replace("IFCLABEL('Reference A')","IFCLABEL('Measured')"));
   const stages = {opened,read,eligibility,edit,save};
   const timing = Object.fromEntries(Object.entries(stages).map(([name,{elapsedMs,progress,firstProgressMs}]) =>
    [name,{elapsedMs:+elapsedMs.toFixed(2),progress,firstProgressMs:firstProgressMs === undefined ? null : +firstProgressMs.toFixed(2)}]));
   console.log(JSON.stringify({edition,entityCount,sourceBytes:bytes.size,timing}));
  } finally { worker.terminate(); }
 }
}

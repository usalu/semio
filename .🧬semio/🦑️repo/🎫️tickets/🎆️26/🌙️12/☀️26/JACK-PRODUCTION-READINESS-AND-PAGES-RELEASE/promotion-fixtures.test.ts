import assert from "node:assert/strict";
import { test } from "bun:test";
import { mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import Ajv from "ajv";
import { captureCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { collectJackReleaseFixtures } from "./promote-accepted-jack-site";
import fixture from "./promotion-fixtures-cases.json" with {type:"json"};

const source = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp";
const records = [["🔖️protocol/🔣️.json",'{"version":1}'],["🧪️tests/🔖️protocol/🔣️.json",'{"vectors":[]}']] as const;

test("promotion uses the accepted guide and exact retained LSP contract", async () => {
  const valid = new Ajv().compile({type:"array",minItems:5,maxItems:5,items:{type:"object",additionalProperties:false,required:["case","accepted"],properties:{case:{enum:["exact","wrong-guide","wrong-contract","wrong-checkout","wrong-digest"]},accepted:{type:"boolean"}}}});
  assert(valid(fixture),JSON.stringify(valid.errors));
  const generated = join(import.meta.dirname,"🗑️generated");
  const box = await realpath(await mkdtemp(join(generated,"pf-")));
  const workspace = join(box,"w"), copied = join(box,"c"), altered = join(box,"d"), wrongGuide = join(box,"wrong.json");
  const guide = join(generated,"mm","tree","🏢️semio-tech/🔣️jack/🧪️tests/reference-cases.json");
  const prior = process.env.SEMIO_LAND_CACHE;
  const cache = await mkdtemp(join(generated,"c"));
  process.env.SEMIO_LAND_CACHE = cache;
  const signal = new AbortController().signal;
  try {
    for (const [file, text] of records) {
      for (const root of [join(workspace,source),copied,altered]) {
        const path = join(root,file);
        await mkdir(dirname(path),{recursive:true});
        await writeFile(path,text,{flag:"wx"});
      }
    }
    await writeFile(wrongGuide,'{"guide":"stale"}',{flag:"wx"});
    await writeFile(join(altered,records[0][0]),'{"version":2}');
    const snapshot = await captureCheckoutSnapshotV1({workspace,entries:["✏️s"]});
    for (const row of fixture) {
      const result = await collectJackReleaseFixtures(workspace,
        row.case === "wrong-checkout" ? workspace : snapshot.root,
        row.case === "wrong-digest" ? "f".repeat(64) : snapshot.digest,
        row.case === "wrong-contract" ? altered : copied,
        row.case === "wrong-guide" ? wrongGuide : guide,signal).then(value=>({value}),error=>({error}));
      if (row.accepted && "error" in result) throw result.error;
      assert.equal("value" in result,row.accepted,row.case);
      if ("value" in result) assert.deepEqual(result.value.lsp.map(([path,bytes])=>[path,bytes.toString("utf8")]),records);
    }
  } finally {
    if (prior===undefined) delete process.env.SEMIO_LAND_CACHE;
    else process.env.SEMIO_LAND_CACHE=prior;
    await Promise.all([box,cache].map(path=>rm(path,{recursive:true,force:true})));
  }
}, 60_000);

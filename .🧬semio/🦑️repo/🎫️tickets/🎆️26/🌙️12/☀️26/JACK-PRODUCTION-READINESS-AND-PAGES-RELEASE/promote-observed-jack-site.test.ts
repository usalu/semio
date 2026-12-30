import assert from "node:assert/strict";
import { test } from "bun:test";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import Ajv from "ajv";
import { admitObservedPublication } from "./promote-observed-jack-site";
import { releaseComponentPins } from "./verify-component-snapshot";
import fixture from "./observed-promotion-cases.json" with {type:"json"};

const hash = (bytes:Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const bytes = (value:unknown) => Buffer.from(JSON.stringify(value));

test("an observed site can only supply promotion inputs with its exact publisher and source evidence", () => {
  const valid = new Ajv().compile({type:"array",minItems:10,maxItems:10,items:{type:"object",additionalProperties:false,required:["case","valid"],properties:{case:{enum:["exact","changed-observer","changed-manifest","foreign-site","wrong-source","wrong-pins","wrong-opening","foreign-opening-core","reused-descriptor","unbound-parent-log"]},valid:{type:"boolean"}}}});
  assert(valid(fixture),JSON.stringify(valid.errors));
  const workspace = process.cwd();
  const site = resolve("fixture-site"), observerReceipt = resolve("fixture-observer.json");
  const siteId = "0123456789abcdef", sourceSnapshotDigest = "1".repeat(64), sourceRoot = resolve("fixture-snapshot");
  const manifest = bytes({site:siteId});
  const parentRunId="20261229T170000000Z-10-abcdef",descriptorRunId="20261229T170000000Z-14-abcdef",parentLogSha256="2".repeat(64),parentRecordSha256="3".repeat(64);
  const openingLink={o1Run:"20261229T170000000Z-11-abcdef",coreRun:"20261229T170000000Z-12-abcdef",producerRun:"20261229T170000000Z-13-abcdef"};
  const openingEvidence={descriptorDigest:sourceSnapshotDigest,receipt:{coreRun:openingLink.coreRun,o1Run:openingLink.o1Run},coreEvidence:{receipt:{priorRun:openingLink.o1Run}}};
  const source={sourceRoot,parentRunId,descriptorRunId,parentLogSha256,parentRecordSha256,sourceSnapshotDigest};
  for (const row of fixture) {
    const observer = {
      schema:"semio.jack.browser-site-observer/v1",site:row.case === "foreign-site" ? resolve("foreign") : site,cwd:workspace,siteId,
      manifestSha256:row.case === "changed-manifest" ? "f".repeat(64) : hash(manifest),sourceSnapshotDigest,
    };
    const observerBytes = bytes(observer);
    const handoff = {
      schema:"semio.jack.descriptor-site-handoff/v1",site,observerReceipt,
      observerReceiptSha256:row.case === "changed-observer" ? "f".repeat(64) : hash(observerBytes),
      source:{...source,
        sourceSnapshotDigest:row.case==="wrong-source"?"f".repeat(64):sourceSnapshotDigest,
        descriptorRunId:row.case==="reused-descriptor"?openingLink.producerRun:descriptorRunId,
        parentLogSha256:row.case==="unbound-parent-log"?"":parentLogSha256,
      },openingLink,
      openingEvidence:{
        ...openingEvidence,
        descriptorDigest:row.case==="wrong-opening"?"f".repeat(64):sourceSnapshotDigest,
        receipt:{...openingEvidence.receipt,coreRun:row.case==="foreign-opening-core"?descriptorRunId:openingLink.coreRun},
      },
      releasePins:row.case === "wrong-pins" ? [] : releaseComponentPins,
    };
    const run = () => admitObservedPublication(bytes(handoff),observerBytes,site,observerReceipt,manifest,workspace);
    if (row.valid) assert.deepEqual(run(),{source,openingLink,openingEvidence,manifestSha256:hash(manifest),pins:releaseComponentPins});
    else assert.throws(run);
  }
});

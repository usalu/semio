import { randomBytes } from "node:crypto";
import { closeSync, constants, fstatSync, ftruncateSync, lstatSync, openSync, unlinkSync, writeSync } from "node:fs";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type { PublishedArtifactGenerationV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import { readSiteRecordV1, sameSiteRecordFactsV1, siteRecordFactsV1, siteRecordIdentityV1, siteRecordLocationV1 } from "../../🎯️flow-task/📬️receipt/📁️record/🟦️.ts";
import type { NativeBuildCallerCapabilitiesV1 } from "../../📋️contract/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

type Task = NonNullable<NativeBuildCallerCapabilitiesV1["producerTask"]>;
type Output = Task["outputs"][number];
type Binding = Readonly<{ holder: string; producer: string; sourceDigest: string; graph: string }>;
type RecordV1 = Binding & Readonly<{ version: 1; path: string; owner: string; artifact: PublishedArtifactGenerationV1["files"] | null }>;
const policy = schema.definitions.Policy.const;
const location = (root: string, receipt: string) => siteRecordLocationV1(root, receipt, policy.prefix, "");
const same = sameSiteRecordFactsV1;
const identity = siteRecordIdentityV1;
const read = (file: string) => readSiteRecordV1(file, policy.maximumBytes);
const empty = (binding: Binding, output: Pick<Output, "path" | "owner">): RecordV1 =>
  ({ version: 1, ...binding, path: output.path, owner: output.owner, artifact: null });
const receiptText = (value: RecordV1): Buffer => {
  const bytes = Buffer.from(JSON.stringify(value));
  if (bytes.length > policy.maximumBytes || validateJsonSchemaSubset(schema, value).length) throw Error("Bounded static producer receipt required");
  return bytes;
};
const write = (descriptor: number, bytes: Buffer) => {
  for (let offset = 0; offset < bytes.length;) {
    const written = writeSync(descriptor, bytes, offset, bytes.length - offset, offset);
    if (written === 0) throw Error("Static producer receipt write stalled");
    offset += written;
  }
  ftruncateSync(descriptor, bytes.length);
};

/** 🧾️ Reserves one physical receipt per declared producer output while its parent awaits settlement. */
export async function withStaticProducerRecordsV1<T>(root: string, binding: Binding, outputs: readonly Pick<Output, "path" | "owner">[], body: (outputs: Task["outputs"]) => Promise<T>): Promise<T> {
  const held: Output[] = [];
  try {
    for (const output of outputs) {
      const holder = randomBytes(policy.holderBytes).toString("hex"), { lock, path } = location(root, holder);
      const directory = identity(lstatSync(lock, { bigint: true }));
      const bytes = receiptText(empty(binding, output));
      const descriptor = openSync(path, constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL | (constants.O_NOFOLLOW ?? 0), 0o600);
      try {
        const receipt = Object.freeze({ version: 1 as const, holder, directory, file: identity(fstatSync(descriptor, { bigint: true })) });
        held.push(Object.freeze({ ...output, receipt }));
        write(descriptor, bytes);
      } finally { closeSync(descriptor); }
    }
    return await body(Object.freeze([...held]));
  } finally {
    for (const { receipt } of held) {
      const { lock, path } = location(root, receipt.holder);
      const current = lstatSync(path, { bigint: true, throwIfNoEntry: false });
      if (current && same(receipt.directory, identity(lstatSync(lock, { bigint: true }))) && same(receipt.file, identity(current))) unlinkSync(path);
    }
  }
}

function receiptRecord(root: string, binding: Binding, output: Output) {
  const { receipt } = output, { lock, path } = location(root, receipt.holder);
  const checked = read(path);
  if (!same(receipt.directory, identity(lstatSync(lock, { bigint: true }))) || !same(receipt.file, identity(checked.stat))) throw Error("Live static producer receipt required");
  const value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(checked.bytes)) as RecordV1;
  if (validateJsonSchemaSubset(schema, value).length || !receiptText({ ...value, artifact: null }).equals(receiptText(empty(binding, output)))) {
    throw Error("Exact static producer receipt required");
  }
  return { path, checked, value };
}

/** 📥️ Reads the settled publication evidence from the still-held producer receipt. */
export function readStaticProducerRecordV1(root: string, binding: Binding, output: Output): PublishedArtifactGenerationV1 {
  const { value } = receiptRecord(root, binding, output);
  if (value.artifact === null) throw Error("Static output did not publish its generation");
  return { path: value.path, owner: value.owner, files: value.artifact };
}

/** ✏️ Settles the exact reserved receipt with evidence captured during the live publication callback. */
export function writeStaticProducerRecordV1(root: string, binding: Binding, output: Output, artifact: PublishedArtifactGenerationV1): void {
  if (artifact.path !== output.path || artifact.owner !== output.owner) throw Error("Exact static publication owner required");
  const { path, checked, value } = receiptRecord(root, binding, output);
  if (value.artifact !== null) throw Error("Static output published its generation twice");
  const bytes = receiptText({ ...value, artifact: artifact.files });
  const descriptor = openSync(path, constants.O_WRONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0));
  try {
    if (!same(siteRecordFactsV1(checked.stat), siteRecordFactsV1(fstatSync(descriptor, { bigint: true })))) throw Error("Static producer receipt changed");
    write(descriptor, bytes);
  } finally { closeSync(descriptor); }
  const settled = read(path);
  if (!settled.bytes.equals(bytes) || !same(output.receipt.file, identity(settled.stat))) throw Error("Static producer receipt changed");
}

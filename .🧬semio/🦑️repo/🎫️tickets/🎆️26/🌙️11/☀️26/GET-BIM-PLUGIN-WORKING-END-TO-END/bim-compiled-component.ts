import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, realpath } from "node:fs/promises";
import { resolve } from "node:path";
import { compileJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import buildSchema from "./bim-quarantined-build.schema.json";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";

type CompilerModel = Readonly<{componentSha256:string;componentReceiptSha256:string}>;
type GuardedBuild = Readonly<{
  candidateDigest:string;
  candidateReceipt:string;
  laneRoot:string;
  workspace:string;
  state:string;
  raw:string;
  storeReceipt:string;
  storeReceiptSha256:string;
  compiler:CompilerModel & Readonly<{sourceRoot:string;provenance:string;provenanceSha256:string}>;
}>;
const buildValidator = compileJsonSchemaSubset(buildSchema);

/** 🧷 Reads and validates the separately pinned guarded compiler build receipt. */
export async function readGuardedBimBuildV1(path:string, pin:string, signal?:AbortSignal):Promise<GuardedBuild> {
  assert.ok(/^[a-f0-9]{64}$/u.test(pin),"Expected the guarded BIM build receipt digest");
  signal?.throwIfAborted();
  const target = resolve(path);
  assert.equal(await realpath(target),target,"Expected a physical guarded BIM build receipt");
  const observed = await lstat(target);
  assert.ok(observed.isFile() && observed.size > 0 && observed.size <= 64 * 1024,"Expected a bounded guarded BIM build receipt");
  const file = await open(target, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0));
  try {
    const info = await file.stat();
    assert.ok(info.isFile() && info.dev === observed.dev && info.ino === observed.ino && info.size === observed.size,"The guarded BIM build receipt changed");
    const buffer = Buffer.alloc(info.size + 1);
    let size = 0;
    while (size < buffer.length) {
      signal?.throwIfAborted();
      const { bytesRead } = await file.read(buffer,size,buffer.length-size,size);
      if (bytesRead === 0) break;
      size += bytesRead;
    }
    signal?.throwIfAborted();
    const bytes = buffer.subarray(0,size);
    assert.ok(size === info.size && createHash("sha256").update(bytes).digest("hex") === pin,"The guarded BIM build receipt changed");
    const build = JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
    assert.deepEqual(buildValidator.validate(build),[],"Invalid guarded BIM build receipt");
    return build;
  } finally {
    await file.close();
  }
}

/** 🔗 Binds the shipped BIM model receipt to the native compiler pass that issued it. */
export function assertGuardedBimComponentReceiptV1(text:string,compiler:CompilerModel) {
  const receipt = parseComponentReceiptV1(text);
  assert.ok(receipt.pluginId === "bim" && receipt.packageId === "semio:bim" && receipt.profile === "release",
    "Expected the shipped BIM component receipt");
  assert.equal(receipt.wasmSha256,compiler.componentSha256,"The shipped BIM artifact differs from the native compiler pass");
  assert.equal(createHash("sha256").update(text).digest("hex"),compiler.componentReceiptSha256,
    "The shipped BIM component receipt differs from the compiler pass");
  return receipt;
}

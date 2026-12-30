import { admitCanonicalCheckpointPairV1, type DocumentOpenCheckpointV1, type DocumentScope } from "@semio-tech/framework/directory/schema";
import { admitCheckpointSelectionV1, decodeCanonicalCheckpointPairV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🟦️.ts";

const hex = (bytes: readonly number[] | Uint8Array) => Array.from(bytes, byte => byte.toString(16).padStart(2,"0")).join("");
async function sha256(bytes: Uint8Array): Promise<string> {
  const copy = Uint8Array.from(bytes);
  try { return hex(new Uint8Array(await crypto.subtle.digest("SHA-256", copy))); }
  finally { copy.fill(0); }
}

/** 🪢 Verifies one selected canonical pair with the browser's own digest implementation. */
export async function verifyCheckpointWebCryptoV1(body: Uint8Array, scope: DocumentScope, selection: DocumentOpenCheckpointV1, committedHead: number) {
  if (!Number.isSafeInteger(committedHead) || committedHead < 0) throw Error("checkpoint.head");
  const pair = decodeCanonicalCheckpointPairV1(body);
  admitCanonicalCheckpointPairV1(pair, scope, admitCheckpointSelectionV1(selection));
  if (pair.baselineFrontier.lastCommitSeq !== committedHead) throw Error("checkpoint.head");
  if (await sha256(pair.packBytes) !== hex(pair.pack.sha256)) throw Error("checkpoint.pack-digest");
  if (await sha256(pair.sprBytes) !== hex(pair.spr.sha256)) throw Error("checkpoint.spr-digest");
  const combined = new Uint8Array(pair.packBytes.length + pair.sprBytes.length);
  try {
    combined.set(pair.packBytes);
    combined.set(pair.sprBytes, pair.packBytes.length);
    const aggregateSha256 = await sha256(combined);
    if (aggregateSha256 !== hex(pair.aggregateSha256)) throw Error("checkpoint.aggregate-digest");
    return {spaceId:pair.scope.spaceId,documentId:pair.scope.documentId,checkpointId:hex(pair.activeCheckpointId),descriptorDigestV1:hex(pair.descriptorDigestV1),head:committedHead,aggregateSha256};
  } finally { combined.fill(0); }
}

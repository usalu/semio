import { expect, test } from "bun:test";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import { verifyCheckpointWebCryptoV1 } from "./ifc-checkpoint-webcrypto";
import { verifyIfcCheckpoint } from "./ifc-checkpoint-binding";

const item = fixture.pairs.find(row => row.id === "checked-in-multi-record")!;
const { spaceId, documentId, ...selected } = item.selection;
const selection = {...selected, aggregateSha256:item.aggregateSha256};
const head = selection.baselineFrontier.lastCommitSeq;
const scope = {spaceId,documentId};

test("browser Web Crypto agrees with the existing independent checkpoint verifier", async () => {
  const bytes = Uint8Array.from(Buffer.from(item.bodyHex,"hex"));
  expect(await verifyCheckpointWebCryptoV1(bytes,scope,selection,head)).toEqual(verifyIfcCheckpoint(bytes,scope,selection,head));
});

test("rejects foreign selection, head and corrupted body", async () => {
  const make = () => Uint8Array.from(Buffer.from(item.bodyHex,"hex"));
  await expect(verifyCheckpointWebCryptoV1(make(),{...scope,documentId:"foreign"},selection,head)).rejects.toThrow();
  await expect(verifyCheckpointWebCryptoV1(make(),scope,selection,head+1)).rejects.toThrow();
  const bytes=make(); bytes[bytes.length-1]^=1;
  await expect(verifyCheckpointWebCryptoV1(bytes,scope,selection,head)).rejects.toThrow();
});

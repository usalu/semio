import type { Buffer } from "node:buffer";

type CheckpointRecordIndexV1 = Readonly<{
  bytes: number;
  hash: string;
  plainBytes: number;
  plainHash: string;
}>;

export function encodeCheckpointRecordV1(
  plain: Uint8Array,
  encode?: (bytes: Uint8Array) => Uint8Array,
): Readonly<{ bytes: Buffer; index: CheckpointRecordIndexV1 }>;

export function decodeCheckpointRecordV1(
  bytes: Uint8Array,
  index: CheckpointRecordIndexV1,
  maximumPlainBytes: number,
): Buffer | undefined;

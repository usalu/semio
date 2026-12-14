import schema from "./🧬️schema/🔣️.json" with { type: "json" };

type Phase = "request" | "result" | "accepted" | "settled" | "release";
type Outcome = "pending" | "refused" | "applied";

type WitnessPageIdentity = Readonly<{
  receiver: number;
  operationId: string;
  tokenGeneration: string;
  sequence: number;
  attempt: number;
  admissionGeneration: string;
  requestId: string;
}>;

/** 📬️ An exact page token, immutable admission birth and one paid control exchange identity. */
export type WitnessPageAckV1 = WitnessPageIdentity & (
  | Readonly<{ phase: "request"; outcome: null }>
  | Readonly<{ phase: Exclude<Phase, "request">; outcome: Outcome }>
);

const contract = schema.$defs.Framing.const;
const magic = new TextEncoder().encode(contract.magic);
const bytes = magic.length + contract.bodyBytes;
const at = contract.offsets;
const phases = contract.phases as readonly Phase[];
const outcomes = contract.outcomes as readonly (Outcome | null)[];
const maximumU64 = 0xffffffffffffffffn;

function decimalU64(value: string): bigint {
  if (typeof value !== "string" || !/^(?:0|[1-9][0-9]{0,19})$/u.test(value)) throw new Error("witness page acknowledgement: invalid identity");
  const parsed = BigInt(value);
  if (parsed > maximumU64) throw new Error("witness page acknowledgement: invalid identity");
  return parsed;
}

function isUnsigned(value: number, maximum: number): boolean {
  return Number.isInteger(value) && value >= 0 && value <= maximum;
}

/** 📤️ Encodes the closed witness control frame in the shared little-endian wire format. */
export function encodeWitnessPageAckV1(frame: WitnessPageAckV1): Uint8Array {
  const phase = phases.indexOf(frame.phase);
  const outcome = outcomes.indexOf(frame.outcome);
  if (phase < 0 || outcome < 0 || (phase === 0) !== (outcome === 0) ||
      !isUnsigned(frame.receiver, 0xffffffff) || !isUnsigned(frame.sequence, 0xffffffff) || !isUnsigned(frame.attempt, 0xff)) {
    throw new Error("witness page acknowledgement: invalid frame");
  }
  const request = decimalU64(frame.requestId);
  if (request === 0n) throw new Error("witness page acknowledgement: invalid request");
  const output = new Uint8Array(bytes);
  output.set(magic);
  const body = new DataView(output.buffer, magic.length, contract.bodyBytes);
  body.setUint8(at.phase, phase);
  body.setUint8(at.outcome, outcome);
  body.setUint32(at.receiver, frame.receiver, true);
  body.setBigUint64(at.operationId, decimalU64(frame.operationId), true);
  body.setBigUint64(at.tokenGeneration, decimalU64(frame.tokenGeneration), true);
  body.setUint32(at.sequence, frame.sequence, true);
  body.setUint8(at.attempt, frame.attempt);
  body.setBigUint64(at.admissionGeneration, decimalU64(frame.admissionGeneration), true);
  body.setBigUint64(at.requestId, request, true);
  return output;
}

/** 📥️ Decodes exact framing and leaves action ownership and paid settlement to the transport. */
export function decodeWitnessPageAckV1(frame: Uint8Array): WitnessPageAckV1 | null {
  if (frame.byteLength !== bytes || !magic.every((value, index) => frame[index] === value)) return null;
  const body = new DataView(frame.buffer, frame.byteOffset + magic.length, contract.bodyBytes);
  const phase = phases[body.getUint8(at.phase)];
  const outcome = outcomes[body.getUint8(at.outcome)];
  const request = body.getBigUint64(at.requestId, true);
  if (phase === undefined || outcome === undefined || request === 0n) return null;
  const identity = {
    receiver: body.getUint32(at.receiver, true),
    operationId: body.getBigUint64(at.operationId, true).toString(),
    tokenGeneration: body.getBigUint64(at.tokenGeneration, true).toString(),
    sequence: body.getUint32(at.sequence, true),
    attempt: body.getUint8(at.attempt),
    admissionGeneration: body.getBigUint64(at.admissionGeneration, true).toString(),
    requestId: request.toString(),
  };
  if (phase === "request") return outcome === null ? { ...identity, phase, outcome } : null;
  return outcome === null ? null : { ...identity, phase, outcome };
}

/** ✉️ Oracle adapter of the ipc case: Ajv judges every shared message against the daemon schema and Node's Buffer builds the bytes of every frame, both written from the schema and the frame description without the native codec.
 *
 * @see ./🥒️.feature
 * @see https://ajv.js.org/
 * @see https://nodejs.org/api/buffer.html
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const VECTORS = "shared://🌀️control-plane/🔣️.json";
const CONTROL_FRAMES = "shared://🌀️control-plane/control-frames.json";
const HANDSHAKE = "shared://✉️ipc/handshake.json";
const SKEW = "shared://✉️ipc/skew.json";
const SCHEMA = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json";
const CONTROL_KIND = 1;

type Message = { type: string; code?: string; session?: { status: string }; sessions?: { status: string }[] };
type Variant = { properties: { type: { const: string }; code?: { enum: string[] } } };
type Schema = { definitions: { ClientMessage: { oneOf: Variant[] }; ServerMessage: { oneOf: Variant[] }; Session: { properties: { status: { enum: string[] } } } } };
type Vectors = { valid: Message[]; invalid: unknown[]; frames: { name: string; kind: number; session_id: string; data_hex: string }[] };

/** 📖️ The daemon schema of the dashboard. */
function schemaOf(ctx: AdapterContext): Schema {
  return JSON.parse(readFileSync(join(ctx.repoRoot, SCHEMA), "utf8")) as Schema;
}

/** 🧫️ A committed JSON file. */
function committed<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** ⚖️ Ajv with the daemon schema compiled. */
function validator(ctx: AdapterContext): (value: unknown) => boolean {
  const validate = new Ajv({ strict: false }).compile(schemaOf(ctx));
  return (value) => validate(value) === true;
}

/** 🧮️ The JSON text with the members of every object in key order. */
function canonical(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
  if (value !== null && typeof value === "object") return `{${Object.entries(value).sort(([left], [right]) => (left < right ? -1 : 1)).map(([name, member]) => `${JSON.stringify(name)}:${canonical(member)}`).join(",")}}`;
  return JSON.stringify(value);
}

/** 🧱️ One frame as Node's Buffer lays it out: `u32 le length | u8 kind | payload`. */
function framed(kind: number, payload: Buffer): Buffer {
  const length = Buffer.alloc(4);
  length.writeUInt32LE(payload.length + 1);
  return Buffer.concat([length, Buffer.from([kind]), payload]);
}

/** ✂️ The control payloads read back from the frame bytes however they were cut into pieces of one byte. */
function reassembled(bytes: Buffer): Buffer[] {
  let received = Buffer.alloc(0);
  const found: Buffer[] = [];
  for (const byte of bytes) {
    received = Buffer.concat([received, Buffer.from([byte])]);
    while (received.length >= 4 && received.length >= 4 + received.readUInt32LE(0)) {
      const length = received.readUInt32LE(0);
      if (received[4] === CONTROL_KIND) found.push(received.subarray(5, 4 + length));
      received = received.subarray(4 + length);
    }
  }
  return found;
}

const sorted = (words: string[]): string[] => [...new Set(words)].sort();

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "valid-vectors-survive": {
      oracle: (ctx) => {
        const valid = validator(ctx);
        const vectors = committed<Vectors>(ctx, VECTORS).valid.map((message) => ({ type: message.type, survives: valid(message) && canonical(JSON.parse(JSON.stringify(message))) === canonical(message) }));
        return { projection: { vectors } };
      },
    },
    "invalid-vectors-refused": {
      oracle: (ctx) => {
        const valid = validator(ctx);
        return { projection: { vectors: committed<Vectors>(ctx, VECTORS).invalid.map((message) => ({ refused: !valid(message) })) } };
      },
    },
    "vectors-cover-schema": {
      oracle: (ctx) => {
        const schema = schemaOf(ctx);
        const vectors = committed<Vectors>(ctx, VECTORS).valid;
        const types = sorted([...schema.definitions.ClientMessage.oneOf, ...schema.definitions.ServerMessage.oneOf].map((variant) => variant.properties.type.const));
        const statuses = sorted(schema.definitions.Session.properties.status.enum);
        const codes = sorted(schema.definitions.ServerMessage.oneOf.find((variant) => variant.properties.type.const === "error")!.properties.code!.enum);
        const sessions = vectors.flatMap((message) => [message.session, ...(message.sessions ?? [])]).filter((session) => session !== undefined);
        return {
          projection: {
            messageTypes: types,
            typesWithoutVector: types.filter((type) => !vectors.some((message) => message.type === type)),
            statuses,
            statusesWithoutVector: statuses.filter((status) => !sessions.some((session) => session!.status === status)),
            errorCodes: codes,
            codesWithoutVector: codes.filter((code) => !vectors.some((message) => message.code === code)),
            nativeErrorCodes: codes,
          },
        };
      },
    },
    "frames-carry-same-bytes": {
      oracle: (ctx) => {
        const chunks = committed<Vectors>(ctx, VECTORS).frames.map((frame) => {
          const id = Buffer.from(frame.session_id, "utf8");
          const prefix = Buffer.alloc(2);
          prefix.writeUInt16LE(id.length);
          return { name: frame.name, frameHex: framed(frame.kind, Buffer.concat([prefix, id, Buffer.from(frame.data_hex, "hex")])).toString("hex") };
        });
        const controls = committed<{ cases: { name: string; payload: string }[] }>(ctx, CONTROL_FRAMES).cases.map((row) => {
          const payload = Buffer.from(row.payload, "utf8");
          const frame = framed(CONTROL_KIND, payload);
          const whole = reassembled(frame);
          return { name: row.name, frameHex: frame.toString("hex"), reassembled: whole.length === 1 && whole[0]!.equals(payload) };
        });
        return { projection: { chunks, controls } };
      },
    },
    "refusals-are-loud": {
      oracle: (ctx) => {
        const valid = validator(ctx);
        const expected = committed<Record<string, { code: string } & Record<string, unknown>>>(ctx, HANDSHAKE);
        const projection = Object.fromEntries(Object.entries(expected).map(([name, refusal]) => [name, valid({ type: "error", message: name, code: refusal.code }) ? refusal : { code: "invalid" }]));
        return { projection };
      },
    },
    "skew-is-described": {
      oracle: (ctx) => {
        const rows = committed<Record<string, { clientProtocol: number; daemonProtocol: number }>>(ctx, SKEW);
        const read = (name: string) => ({ incompatible: rows[name]!.clientProtocol !== rows[name]!.daemonProtocol, names: true });
        return { projection: { build: read("build"), protocol: read("protocol") } };
      },
    },
  },
});

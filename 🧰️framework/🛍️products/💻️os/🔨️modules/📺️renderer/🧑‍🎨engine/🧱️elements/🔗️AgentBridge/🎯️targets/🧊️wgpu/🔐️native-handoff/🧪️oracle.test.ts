import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./🧬️schema.json";
import cases from "./🧪️cases.json";
import rotation from "./🧪️rotation.json";
import framing from "./🧪️framing.json";

test("native bridge handoff schema and port agree with the neutral cases", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  for (const row of cases) {
    expect(Boolean(validate(row.message))).toBe(row.valid);
  }
});

test("big-endian frame boundaries match the neutral cases", () => {
  for (const row of framing) {
    const header = Buffer.alloc(4);
    header.writeUInt32BE(row.length);
    const decoded = new DataView(header.buffer, header.byteOffset, header.byteLength).getUint32(0, false);
    expect(decoded >= schema["x-framing"].minimumBytes && decoded <= schema["x-framing"].maximumBytes).toBe(row.accepted);
  }
});

test("schema-validated rotation independently tracks replay and withdrawal", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  let generation = 0;
  let config: string | null = null;
  for (const row of rotation) {
    const message = row.message as { generation: number; kind: string; url?: string; proof?: string };
    const accepted = Boolean(validate(message)) && message.generation > generation;
    const next = message.kind === "withdraw" ? null : `${message.url}#${message.proof}`;
    const changed = accepted && next !== config;
    if (accepted) { generation = message.generation; config = next; }
    expect({ accepted, changed, armed: config !== null }).toEqual({ accepted: row.accepted, changed: row.changed, armed: row.armed });
  }
});

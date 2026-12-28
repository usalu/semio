import assert from "node:assert/strict";
import Ajv, { type Schema } from "ajv";

type Event = {
  kind: "begin" | "file" | "finish" | "abort";
  sequence: string;
  index?: number;
  total?: number;
  accepted: boolean;
};

const fixture = process.argv[2];
assert.ok(fixture, "Pass the pick protocol fixture");
const rows: Event[] = await Bun.file(fixture).json();
const ajv = new Ajv();
let latest = 0n;
let owner: string | null = null;
let remaining: number | null = null;
let received = 0;

for (const row of rows) {
  const clauses: Schema[] = [];
  if (row.kind === "begin" && BigInt(row.sequence) > latest) {
    clauses.push({
      required: ["sequence"],
      properties: { sequence: { type: "string", pattern: "^[1-9][0-9]{0,18}$" } },
    });
  }
  if (row.kind === "file" && owner !== null && remaining !== 0) {
    clauses.push({
      required: ["sequence", "index", "total"],
      properties: {
        sequence: { const: owner },
        index: { const: received },
        total: remaining === null
          ? { type: "integer", minimum: 1, maximum: 4096 }
          : { const: received + remaining },
      },
    });
  }
  if (owner !== null && (row.kind === "abort" || row.kind === "finish" && remaining === 0)) {
    clauses.push({ required: ["sequence"], properties: { sequence: { const: owner } } });
  }
  const accepted = clauses.length > 0 && ajv.validate({ type: "object", anyOf: clauses }, row);
  assert.equal(accepted, row.accepted, JSON.stringify(row));
  if (!accepted) continue;
  switch (row.kind) {
    case "begin":
      owner = row.sequence;
      latest = BigInt(owner);
      remaining = null;
      received = 0;
      break;
    case "file":
      received++;
      remaining = row.total! - received;
      break;
    default:
      owner = null;
      break;
  }
}

console.log(`${rows.length} guarded pick events passed the Ajv oracle.`);

import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../../🧬️schema/⚛️atomic-group/🔣️.json";

test("atomic history record schema and checkpoint frame fixture", () => {
  const valid = new Ajv().compile({
    type: "object", required: ["historyRecordKind", "critical", "maximumPreparedGroupBytes", "maximumPayloadBytes", "maximumOperations", "maximumEditIdBytes"],
    properties: {
      historyRecordKind: { const: 71 }, critical: { const: true },
      maximumPreparedGroupBytes: { const: 2097152 }, maximumPayloadBytes: { const: 2097161 },
      maximumOperations: { const: 8192 }, maximumEditIdBytes: { const: 256 }
    }
  });
  expect(valid(schema)).toBe(true);
  expect(schema.physicalFrameFlags).toBe(2);
  const physical = Buffer.from(fixture.physicalFramePrefixHex + fixture.cases[0].hex, "hex");
  expect(physical[0]).toBe(physical.length - 1);
  expect(physical.subarray(1).toString("hex")).toBe(fixture.physicalFrameBodyHex);
  const validateProjection = new Ajv({ strict: false }).compile(schema);
  expect(validateProjection({ version: 1, checkpointHex: fixture.cases[0].hex })).toBe(true);
  expect(validateProjection({ version: 2, checkpointHex: fixture.cases[0].hex })).toBe(false);
  for (const sample of fixture.cases) {
    const bytes = Buffer.from(sample.hex, "hex");
    const prefix = Buffer.from(fixture.prefixHex, "hex");
    const hasHeader = bytes.length >= 9 && bytes.subarray(0, 4).equals(prefix);
    const count = hasHeader ? bytes.readUInt32LE(5) : 0;
    const validFrame = hasHeader && bytes[4] === 1 && count > 0 && count <= schema.maximumPreparedGroupBytes && bytes.length === count + 9;
    expect(validFrame).toBe(sample.framing);
  }
});

test("record codec requires exact framing and projection fields", async () => {
  const source = await Bun.file(new URL("../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🏪️atomic-hub.rs", import.meta.url)).text();
  const start = source.indexOf("pub fn decode_atomic_history_record");
  const end = source.indexOf("pub fn decode_checkpoint_replay", start);
  const decoder = source.slice(start, end);
  expect(decoder).toContain("extent.checked_add(9) != Some(bytes.len())");
  expect(decoder).toContain("groups.len() != 1");
  const check = source.slice(source.indexOf("pub fn atomic_history_projection_matches"), start);
  for (const field of ["mutation_id", "document_id", "actor", "dependencies", "diff", "timestamp", "transaction", "verb", "line", "references"]) {
    expect(check).toContain(`original.${field} == stored.${field}`);
  }
});

test("committed atomic frame reader binds source and admits one paid header byte per turn", async () => {
  const source = await Bun.file(new URL("../../🛬️decode/🗂️file/📚️frames/🦀️.rs", import.meta.url)).text();
  expect(source).toContain("pub struct RetainedAtomicHistoryFrame");
  expect(source).toContain("self.source!=source.original_source_identity()");
  expect(source).toContain("self.control_identity!=(control.ledger_identity(),control.retirement_recipient_identity())");
  expect(source).toContain("effect.performed(work)?");
  expect(source).toContain("frame.source.authority.is_none()");
  expect(source).toContain("self.position+=1");
  expect(source).toContain("self.header[4]!=1");
  expect(source).toContain("extent.checked_add(9)!=Some(self.range.1-self.range.0)");
});

test("semantic fixture has one exact original edit", () => {
  const data = Buffer.from(fixture.semantic.checkpointHex, "hex");
  expect(data.subarray(0, 5).toString("hex")).toBe("8000470201");
  expect(data.readUInt32LE(5)).toBe(data.length - 9);
  let at = 9;
  expect(data.subarray(at, at += 4).toString("hex")).toBe("80004700");
  const str = () => { const n = data[at++]; const value = data.subarray(at, at + n); at += n; return value.toString(); };
  expect(str()).toBe(fixture.semantic.editId);
  expect(data[at++]).toBe(1);
  expect(str()).toBe(fixture.semantic.mutationId);
  expect(str()).toBe(fixture.semantic.document);
  expect(str()).toBe(fixture.semantic.actor);
  expect([...data.subarray(at, at += 3)]).toEqual([0, 0, 0]);
  expect(str()).toBe(fixture.semantic.schema);
  expect(Buffer.from(str()).toString("hex")).toBe(fixture.semantic.forwardHex);
  expect(str()).toBe(fixture.semantic.schema);
  expect(Buffer.from(str()).toString("hex")).toBe(fixture.semantic.inverseHex);
  expect([...data.subarray(at, at += 4)]).toEqual([1, 2, 3, 1]);
  expect(str()).toBe(fixture.semantic.transactionId);
  expect(str()).toBe(fixture.semantic.tool);
  expect(at).toBe(data.length);
});

test("prepared reader connects verified body to funded causal turns", async () => {
  const source = await Bun.file(new URL("../../🛬️decode/🗂️file/📚️frames/🧩️prepared.rs", import.meta.url)).text();
  expect(source).toContain("RetainedCausalBatchReceiver::new(&batch)");
  expect(source).toContain("receiver.next_turn_demand(&batch,body_limit)");
  expect(source).toContain("effect.performed(work)?");
  expect(source).toContain("receiver.take_row(&batch,row,child,work)");
  expect(source).toContain("self.source!=body.original_source_identity()");
});

test("prepared prefix requires canonical length, UTF-8 identity and a batch", () => {
  for (const sample of fixture.preparedCases) {
    const bytes = Buffer.from(sample.hex, "hex"); let position = 4;
    let good = bytes.subarray(0, 4).equals(Buffer.from("80004700", "hex"));
    const first = bytes[position++]; let length = first & 127;
    if (first & 128) { const second = bytes[position++]; good &&= second > 0 && second < 128; length += second * 128; }
    good &&= length > 0 && length <= 256 && position + length < bytes.length;
    try { new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(position, position + length)); } catch { good = false; }
    expect(good).toBe(sample.valid);
  }
});

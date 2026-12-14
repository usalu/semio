import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../🔨️modules/🧬️schema/🧩️composition/🔎️edge-witness/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./edge-query-metadata.json" with { type: "json" };
test("edge metadata matches its closed schema and portable binary order", () => {
  const q = fixture.query; expect(new Ajv({ strict: true }).validate(schema, q)).toBe(true);
  const parts: Buffer[] = [Buffer.from("EQM1")];
  for (const value of [q.parentArtifactId,q.owner,q.slot,q.entryId,q.childId,q.target.artifactId,q.target.dialect.artifactKind,q.target.dialect.standard,q.target.dialect.subset,q.operationId]) { const bytes=Buffer.from(value); const size=Buffer.alloc(2); size.writeUInt16BE(bytes.length); parts.push(size,bytes); }
  parts.push(Buffer.from(q.parentSnapshotSha256,"hex"),Buffer.from(q.parentSprSha256,"hex"));
  const end=Buffer.alloc(12); end.writeBigUInt64BE(BigInt(q.sourceGeneration)); end.writeUInt32BE(q.entryIndex,8); parts.push(end);
  expect(Buffer.concat(parts).toString("hex")).toBe(fixture.hex);
});

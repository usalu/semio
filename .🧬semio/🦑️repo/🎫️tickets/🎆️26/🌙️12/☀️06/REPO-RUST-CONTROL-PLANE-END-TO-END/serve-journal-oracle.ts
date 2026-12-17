import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { readServeRecordV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🧮️core/🟦️.ts";

const source = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve";
const fixture = JSON.parse(readFileSync(join(source, "🧪️tests", "🧫️fixtures", "journal-read.json"), "utf8"));
const schema = JSON.parse(readFileSync(join(source, "🧬️schema", "🔣️.json"), "utf8"));
const validate = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/definitions/Record" });
const directory = mkdtempSync(join(import.meta.dir, "🗑️generated", "serve-reference-"));
try {
  const log = join(directory, "output.log");
  writeFileSync(log, fixture.log);
  const event = (row: string | Record<string, unknown>) => {
    if (typeof row === "string") return row;
    return JSON.stringify(row.logFile === "{log}" ? { ...row, logFile: log } : row);
  };
  writeFileSync(join(directory, "events.jsonl"), fixture.journal.map(event).join("\n") + "\n");
  writeFileSync(join(directory, "heartbeat"), String(fixture.heartbeatAtMs));
  const result = readServeRecordV1(directory, fixture.nowMs, (pid) => pid === fixture.supervisorPid);
  assert(result && validate(result), JSON.stringify(validate.errors));
  assert.deepEqual(Object.fromEntries(Object.keys(fixture.expect).map((field) => [field, result[field as keyof typeof result]])), fixture.expect);
  process.stdout.write("The TypeScript reader and Ajv verified the physical serve journal fixture.\n");
} finally {
  rmSync(directory, { recursive: true, force: true });
}

import {expect, test} from "bun:test";
import {mkdtempSync, readFileSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv2020 from "ajv/dist/2020";
import {meshGateV1} from "../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import schema from "./🧬️activity.json";
import transcriptSchema from "./🧬️transcript.json";
import fixture from "./🧪️activity.json";

test("the fleet gate writes a schema-valid start and matching audit outcome", async () => {
  const validate = new Ajv2020().compile(schema);
  const validateTranscript = new Ajv2020().compile(transcriptSchema);
  const directory = mkdtempSync(join(tmpdir(), "fleet-activity-"));
  const records = (file: string) => readFileSync(join(directory, file), "utf8").trimEnd().split("\n").map(line => JSON.parse(line));
  try {
    expect(fixture.starts.every(row => validate(row))).toBe(true);
    const success = await meshGateV1("g1-test", "ping", directory);
    const refusal = await meshGateV1("g1-test", "shell", directory);
    expect(success.status).toBe(0);
    expect(refusal.status).toBe(77);
    const [started, ...otherStarts] = records("gate-starts.jsonl");
    const [finished, refused] = records("gate.jsonl");
    expect(validate(started)).toBe(true);
    expect(started).toMatchObject({pid: process.pid, peer: "g1-test", verb: "ping"});
    expect(finished).toMatchObject({id: started.id, atMs: started.atMs, peer: started.peer, verb: started.verb, ok: true});
    expect(refused.ok).toBe(false);
    expect(otherStarts).toHaveLength(0);
    for (const [command, index, outcome] of [["ping", finished, success], ["shell", refused, refusal]] as const) {
      expect(index.capture).toBe("present");
      const transcript = JSON.parse(readFileSync(join(directory, "gate-transcripts", `${index.id}.json`), "utf8"));
      expect(validateTranscript(transcript)).toBe(true);
      expect(transcript).toMatchObject({command, id: index.id, peer: index.peer, atMs: index.atMs,
        finishedAtMs: index.finishedAtMs, durationMs: index.durationMs, exitCode: outcome.status,
        stdout: `${JSON.stringify(outcome.answer)}\n`, stderr: ""});
      expect(transcript.finishedAtMs).toBeGreaterThanOrEqual(transcript.atMs);
    }
  } finally {
    rmSync(directory, {force: true, recursive: true});
  }
});

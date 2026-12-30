import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv";
import baseCases from "./ifc-earlier-description-cases.json";
import cases from "./ifc-earlier-name-native-text.cases.json";
import schema from "./ifc-earlier-name-native-text.schema.json";

const prototype = resolve(process.env.IFC_EDITION_SOURCE_WORKER!);
type Message = {
  kind: string; message?: string; state?: { revision: string; canUndo: boolean }; file?: Blob;
};
const worker = globalThis as unknown as {
  postMessage: (data: Message) => void;
  onmessage: (event: { data: unknown }) => Promise<void>;
};
await import(resolve(prototype, "edition-worker.ts"));
test("Name admission follows closed neutral vectors", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
});

for (const row of cases) test(row.edition + " Name " + row.id, async () => {
  const prior = worker.postMessage, messages: Message[] = [];
  worker.postMessage = message => messages.push(message);
  const send = async (data: unknown) => {
    messages.length = 0;
    await worker.onmessage({ data });
    return messages.at(-1)!;
  };
  try {
    const fixture = baseCases.cases.find(test => test.edition === row.edition)!;
    const source = await readFile(fixture.fixture);
    const original = new Blob([source]);
    const opened = await send({ kind: "open", edition: row.edition, source: original, preview: false, replay: [] });
    expect(opened.kind).toBe("opened");
    const id = BigInt(fixture.entityId), revision = opened.state!.revision;
    const value = "a".repeat(row.repeat) + row.suffix;
    const outcome = await send({ kind: "edit", revision, edit: { kind: "set", id, value } });
    if (row.outcome === "refused") {
      expect(outcome.kind).toBe("error");
      const unchanged = await send({ kind: "export", revision });
      expect(unchanged.kind).toBe("exported");
      expect(Buffer.from(await unchanged.file!.arrayBuffer()).equals(source)).toBe(true);
    } else {
      expect(outcome.kind).toBe("edited");
      expect(outcome.state!.canUndo).toBe(true);
      const exported = await send({ kind: "export", revision: outcome.state!.revision });
      expect(exported.kind).toBe("exported");
      const record = source.toString("utf8").split("\n").find(line => line.startsWith("#" + id + "="))!;
      const originalLabel = row.edition === "IFC4" ? "NOTDEFINED" : "Placed Wall";
      const token = "'" + originalLabel + "'";
      expect(record.split(token).length).toBe(2);
      const expected = source.toString("utf8").replace(record, record.replace(token, "'" + value.replaceAll("'", "''") + "'"));
      expect(Buffer.from(await exported.file!.arrayBuffer()).equals(Buffer.from(expected))).toBe(true);
    }
  } finally { worker.postMessage = prior; }
});

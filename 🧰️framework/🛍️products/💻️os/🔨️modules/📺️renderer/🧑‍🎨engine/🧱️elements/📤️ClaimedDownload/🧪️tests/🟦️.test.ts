import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with { type: "json" };
import { drainClaimedDownload } from "../🟦️.ts";

const schema = { type: "object", required: ["source", "pages", "cases"], additionalProperties: false, properties: { source: { type: "object", required: ["operation", "generation"], additionalProperties: false, properties: { operation: { type: "string" }, generation: { type: "string" } } }, pages: { type: "array", items: { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } } }, cases: { type: "array", items: { type: "object", required: ["name", "expected"], additionalProperties: false, properties: { name: { type: "string" }, expected: { type: "array", items: { type: "string" } } } } } } };
describe("claimed download original source", () => {
  test("neutral vectors admit only a paid matching delivery", async () => {
    expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
    for (const row of fixture.cases) {
      const events: string[] = []; let at = 0; let offset = 0n; const stop = new AbortController();
      const sink = { write: async (bytes: Uint8Array) => { events.push(`write:${[...bytes].join(",")}`); if (row.name === "write-fails") throw Error("sink failed"); }, close: async () => { events.push("close"); if (row.name === "close-fails") throw Error("close failed"); }, abort: async () => { events.push("abort"); } };
      const source = { operation: BigInt(fixture.source.operation), generation: BigInt(fixture.source.generation) };
      let delayed = false;
      const transport = {
        step: async (action: "read" | "acknowledge" | "close" | "cancel", requestedOffset: bigint, length: number) => {
          const receipt = { ...source, generation: row.name === "foreign-source" && action === "read" ? 99n : source.generation };
          if (action === "read") {
            expect(requestedOffset).toBe(offset);
            if (row.name === "cancelled") stop.abort();
            const page = row.name === "empty" ? undefined : fixture.pages[at++];
            return { receipt, acknowledged: false, sourceClosed: false, chunk: { offset, bytes: page === undefined ? undefined : Uint8Array.from(page), outputClosed: page === undefined } };
          }
          if (action === "acknowledge") {
            expect(requestedOffset).toBe(offset);
            expect(length).toBe(fixture.pages[at - 1]!.length);
            events.push(`ack:${requestedOffset}:${length}`);
            if (row.name === "ack-refused") throw Error("ack refused");
            if (row.name === "delayed-ack" && !delayed) {
              delayed = true;
              return { receipt, acknowledged: false, sourceClosed: false };
            }
            offset += BigInt(length);
            return { receipt, acknowledged: true, sourceClosed: false };
          }
          events.push(action === "close" ? "source-close" : "cancel");
          return { receipt, acknowledged: false, sourceClosed: true };
        },
      };
      const task = drainClaimedDownload({ source, filename: "geometry.ifc", mimeType: "application/ifc", maximumBytes: row.name === "zero-cap" ? 0 : row.name === "over-limit" ? 2 : 2048, transport, signal: stop.signal, sinkFactory: async () => sink });
      if (row.name === "complete" || row.name === "delayed-ack") await task; else await expect(task).rejects.toThrow();
      expect(events).toEqual(row.expected);
    }
  });
});

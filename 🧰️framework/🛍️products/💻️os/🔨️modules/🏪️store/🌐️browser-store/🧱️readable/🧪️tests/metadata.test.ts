import { expect, test } from "bun:test";
import laws from "./🧫️fixtures/metadata.json" with { type: "json" };
import { measureHistoryEditMetadataV1 } from "../🧵️edit-metadata.ts";

const bytes = (hex: string) => Uint8Array.from(Buffer.from(hex, "hex"));
function run(payload: Uint8Array, sidecars: boolean, chunkSize: number): string {
  const grammar = measureHistoryEditMetadataV1(1, sidecars, 65_536);
  let request = grammar.next(), position = 0, skipped = 0, value = 0, shift = 0, invalid = false;
  for (let begin = 0; begin < payload.length && !request.done; begin += chunkSize) {
    const chunk = payload.subarray(begin, Math.min(begin + chunkSize, payload.length));
    let at = 0;
    while (!invalid && !request.done && (at < chunk.length || request.value === 0)) {
      const demand = request.value;
      if (typeof demand === "number") {
        const length = Math.min(demand - skipped, chunk.length - at);
        skipped += length; at += length; position += length;
        if (skipped === demand) { skipped = 0; request = grammar.next(0); }
      } else {
        const byte = chunk[at++]!; position++;
        if (demand === "byte") request = grammar.next(byte);
        else {
          if (shift === 63 && byte > 1) { invalid = true; break; }
          if (demand === "number") { value += (byte & 127) * 2 ** shift; if (!Number.isSafeInteger(value)) { invalid = true; break; } }
          if (byte & 128) shift += 7;
          else { request = grammar.next(value); value = 0; shift = 0; }
        }
      }
    }
  }
  if (invalid || !request.done || request.value === undefined) return "invalid";
  return request.value === "complete" && position !== payload.length ? "invalid" : request.value;
}

test("native-shaped metadata counts ignore message, identifier and reference text", () => {
  for (const law of laws.cases) {
    const payload = bytes(law.prefixHex + law.repeatHex.repeat(law.repeat) + law.suffixHex);
    for (const chunk of [1, 3, 7, 1024]) expect(run(payload, law.sidecars, chunk), law.name).toBe(law.expect);
  }
});

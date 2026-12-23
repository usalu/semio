/** 🧪️ The dev blob route refuses a body that does not match the announced address, before it touches its database. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { semioBlobVitePlugin } from "../🟦️.ts";

test("a mismatched address is refused with a typed code", async () => {
  let handle!: (request: unknown, response: unknown, next: () => void) => void;
  semioBlobVitePlugin().configureServer({ middlewares: { use: (handler: unknown) => void (handle = handler as typeof handle) } });
  const listeners = new Map<string, (chunk?: unknown) => void>();
  const announced = Buffer.from(blake3(new Uint8Array([1]))).toString("hex");
  const answer = await new Promise<{ status: number; body: string }>(resolve => {
    const response = { statusCode: 0, setHeader: () => undefined, end: (body: string) => resolve({ status: response.statusCode, body }) };
    handle({ method: "PUT", url: `/semio-blob?hash=${announced}`, on: (event: string, handler: (chunk?: unknown) => void) => void listeners.set(event, handler) }, response, () => resolve({ status: 0, body: "" }));
    listeners.get("data")!(Buffer.from([2]));
    listeners.get("end")!();
  });
  expect(answer).toEqual({ status: 422, body: JSON.stringify({ code: "blob.hash-mismatch" }) });
});

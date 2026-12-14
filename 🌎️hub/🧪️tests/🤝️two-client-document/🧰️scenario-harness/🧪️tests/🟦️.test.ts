import { expect, it } from "bun:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import ts from "typescript";

it("does not put the session token or close reason in a socket-open failure", async () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const start = source.indexOf("export function prepareSocketHelpers(");
  if (start < 0) throw Error("actual socket helper required");
  const js = ts.transpileModule(source.slice(start).replace("export function", "function"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;
  class ClosedSocket {
    static CONNECTING = 0;
    static OPEN = 1;
    readyState = 3;
    binaryType = "";
    constructor(_url: string, _protocols: string[]) {}
    addEventListener(name: string, handler: (event: { code: number; reason: string }) => void) { if (name === "close") handler({ code: 1006, reason: "server-echoed-secret" }); }
  }
  const prepare = new Function("assert", "sleep", "WebSocket", `${js};return prepareSocketHelpers`)(assert, async () => {}, ClosedSocket);
  const secret = "session.v1." + "a".repeat(32) + "." + "b".repeat(64);
  const helpers = prepare({ scenario: { documentId: "d", hubOutput: () => "" }, run: {}, fetchTimed: async () => {}, origin: "http://localhost", wsOrigin: "ws://localhost", decodeServerFrame: () => {}, encodeClientFrame: () => {}, parseDocumentSocketGrantReceiptV1: () => {} });
  let error: unknown;
  try { await helpers.openSocket({ label: "probe", actor: "a", wsUrl: "ws://localhost/document", protocols: ["semio.session.v1", secret] }); } catch (caught) { error = caught; }
  expect(error).toBeInstanceOf(Error);
  expect(String(error)).not.toContain(secret);
  expect(String(error)).not.toContain("server-echoed-secret");
});

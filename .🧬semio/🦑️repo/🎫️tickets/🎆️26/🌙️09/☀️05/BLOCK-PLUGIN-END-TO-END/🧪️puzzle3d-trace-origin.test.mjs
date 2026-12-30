import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { runInNewContext } from "node:vm";
import { request } from "playwright";
import ts from "typescript";

const text = await readFile(new URL("./🧪️pages-puzzle3d-catalog.ts", import.meta.url), "utf8");
const source = ts.createSourceFile("catalog.ts", text, ts.ScriptTarget.Latest, true);
const declaration = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "installImportLogpoints");
assert.ok(declaration);
const { outputText } = ts.transpileModule(declaration.getText(source), { compilerOptions: { target: ts.ScriptTarget.ES2022 } });
const install = (env) => runInNewContext(outputText + "\ninstallImportLogpoints", { assert, process: { env }, URL });
const calls = [];
const requests = [];
const path = "/assets/chunk-9r8lo3-m.js";
const bundle = [
  "const Be=async()=>E===null?T.handle.readAppDocumentArchive",
  "if(K?.drop(),ne.signal.aborted)return;const de=xT(le,ee)",
  'ne.signal.aborted||(K?.drop(),ke==="unchanged"',
].join("\n");
const server = createServer((incoming, outgoing) => {
  requests.push(incoming.url);
  if (incoming.url === path && requests.length === 1) outgoing.end(bundle);
  else outgoing.writeHead(302, { location: "/other-chunk.js" }).end();
});
const client = await request.newContext({ timeout: 5000 });
try {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const origin = new URL("http://127.0.0.1:" + server.address().port);
  const page = { request: client, context: () => ({ newCDPSession: async () => ({ send: async (...args) => calls.push(args) }) }) };
  await install({})(page, origin);
  assert.deepEqual(requests, []);
  assert.deepEqual(calls, []);
  const traced = install({ SEMIO_PUZZLE3D_CDP_IMPORT_TRACE: "1" });
  await traced(page, origin);
  assert.deepEqual(requests, [path]);
  assert.deepEqual(calls.map(([method]) => method), ["Debugger.enable", ...Array(3).fill("Debugger.setBreakpointByUrl")]);
  assert.deepEqual(calls.slice(1).map(([, args]) => [args.lineNumber, args.columnNumber]), [[0, 0], [1, 0], [2, 0]]);
  await assert.rejects(traced(page, origin), /must be present in the served candidate/);
  assert.deepEqual(requests, [path, path]);
  assert.equal(calls.length, 4);
  console.log("Trace disabled by default, then reads exact loopback bytes and refuses redirects");
} finally {
  await client.dispose();
  if (server.listening) await new Promise(resolve => server.close(resolve));
}

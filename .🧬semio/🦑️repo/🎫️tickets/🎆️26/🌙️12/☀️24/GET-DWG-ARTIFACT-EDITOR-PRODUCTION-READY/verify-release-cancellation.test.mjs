import { expect, test } from "bun:test";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { createServer } from "node:http";
import { fileURLToPath } from "node:url";

test("the release verifier exits when cancelled while waiting on its origin", async () => {
  let request;
  const reached = new Promise(resolve => { request = resolve; });
  const server = createServer((_request, response) => {
    response.writeHead(503, { Connection: "close" }).end();
    request();
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const { port } = server.address();
  const script = fileURLToPath(new URL("./verify-dwg-origin.mjs", import.meta.url));
  const child = spawn("repo", ["tools", "exec", "--light", "node", "--", script, "http://127.0.0.1:" + port, "30"], { stdio: "ignore" });
  const exited = once(child, "exit");
  const limit = AbortSignal.timeout(10000);
  const timedOut = new Promise((_, reject) => limit.addEventListener("abort", () => reject(limit.reason), { once: true }));
  try {
    await Promise.race([reached, exited.then(() => { throw new Error("verifier exited before reaching its origin"); }), timedOut]);
    expect(child.kill("SIGINT")).toBe(true);
    const [code, signal] = await Promise.race([exited, timedOut]);
    expect(code !== 0 || signal !== null).toBe(true);
  } finally {
    if (child.exitCode === null && child.signalCode === null) child.kill("SIGTERM");
    await new Promise(resolve => server.close(resolve));
  }
}, 12000);

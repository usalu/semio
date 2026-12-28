import { SCOPED_TRUSTED_MODULE_PROXY_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { blockUnscopedWgpuModuleRelayV1, deniesUnscopedWgpuModuleRouteV1 } from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./cases.json" with { type: "json" };

test.each(cases.routes)("issued WGPU relay decision for $path", ({ path, deny }) => {
  expect(deniesUnscopedWgpuModuleRouteV1(path)).toBe(deny);
});

test("issued browser scope carries an exact unique plugin roster", () => {
  const valid = new Ajv().compile(schema);
  for (const row of cases.scopes) expect(valid(row.scope)).toBe(row.valid);
});

test("issued module routing prevents the raw module request from reaching the generic HTTP relay", async () => {
  const forwarded: string[] = [];
  const handlers: ((request: IncomingMessage, response: ServerResponse, next: () => void) => void)[] = [];
  const plugin = blockUnscopedWgpuModuleRelayV1();
  expect(plugin.enforce).toBe("pre");
  plugin.configureServer({ middlewares: { use(value) { handlers.push(value); } } });
  const [guard] = handlers;
  if (guard === undefined) throw new Error("Missing issued-scope relay guard");
  const server = createServer((request, response) => guard(request, response, () => {
    forwarded.push(request.url ?? "");
    response.statusCode = 202;
    response.end();
  }));
  try {
    await new Promise<void>((ready, refuse) => {
      server.once("error", refuse);
      server.listen(0, "127.0.0.1", ready);
    });
    const address = server.address();
    if (address === null || typeof address === "string") throw new Error("Missing loopback server address");
    const origin = `http://127.0.0.1:${address.port}`;
    const denied = await fetch(origin + SCOPED_TRUSTED_MODULE_PROXY_V1.unscopedHubMount + SCOPED_TRUSTED_MODULE_PROXY_V1.hubRoute);
    expect(denied.status).toBe(404);
    expect(denied.headers.get("cache-control")).toBe("no-store");
    await denied.arrayBuffer();
    const unrelated = "/_semio/hub/sync/documents";
    const allowed = await fetch(origin + unrelated);
    expect(allowed.status).toBe(202);
    await allowed.arrayBuffer();
    expect(forwarded).toEqual([unrelated]);
  } finally {
    server.closeAllConnections();
    if (server.listening) await new Promise<void>(ready => server.close(() => ready()));
  }
});

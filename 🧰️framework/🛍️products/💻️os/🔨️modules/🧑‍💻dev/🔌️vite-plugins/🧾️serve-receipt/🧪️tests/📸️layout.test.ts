import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createServer, type RequestListener } from "node:http";
import type { AddressInfo } from "node:net";
import { createServer as createViteServer, type ViteDevServer } from "vite";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import fixture from "./📸️layout.json" with { type: "json" };
import { preparedLayoutListenerPluginV1, requirePreparedLayoutListenerV1 } from "../📸️layout.ts";

const cases = {
  type: "object",
  additionalProperties: false,
  required: ["version", "cases"],
  properties: {
    version: { const: 1 },
    cases: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["mutation", "accepted"],
        properties: { mutation: { enum: ["none","secret","cut","activation","hub-origin","port","unrelated","replay","redirect","oversize"] }, accepted: { type: "boolean" } },
      },
    },
  },
};

test("a prepared Layout listener proves its actual port, cut and activation over loopback", async () => {
  expect(new Ajv({ strict: true }).validate(cases, fixture)).toBe(true);
  const database = new Database(":memory:");
  try {
    for (const { mutation, accepted } of fixture.cases) {
      let handle: RequestListener = (_request, response) => { response.statusCode = 404; response.end(); };
      const server = createServer((request, response) => handle(request, response));
      await new Promise<void>((resolve, reject) => {
        server.once("error", reject);
        server.listen(0, "127.0.0.1", resolve);
      });
      try {
        const port = (server.address() as AddressInfo).port;
        const secret = "1".repeat(64);
        const identity = { sourceDigest: "a".repeat(64), activation: { variant: "layout", profile: "release" }, hubOrigin: "http://127.0.0.1:6217" };
        const plugin = preparedLayoutListenerPluginV1(mutation === "secret" ? "2".repeat(64) : secret, {
          sourceDigest: mutation === "cut" ? "b".repeat(64) : identity.sourceDigest,
          activation: mutation === "activation" ? { ...identity.activation, profile: "prototype" } : identity.activation,
          hubOrigin: mutation === "hub-origin" ? "http://127.0.0.1:6218" : identity.hubOrigin,
        });
        if (typeof plugin.configureServer !== "function") throw Error("Missing Layout Vite middleware");
        plugin.configureServer({
          httpServer: mutation === "port" ? { address: () => ({ port: port === 65535 ? port - 1 : port + 1 }) } : server,
          middlewares: {
            use: (next: (request: Parameters<RequestListener>[0], response: Parameters<RequestListener>[1], fallback: () => void) => void) => {
              const fallback = handle;
              handle = (request, response) => next(request, response, () => fallback(request, response));
            },
          },
        } as unknown as ViteDevServer);
        if (mutation === "replay") {
          const response = await fetch(`http://127.0.0.1:${port}/__semio_prepared_layout_serve_v1`, {
            headers: { "x-semio-serve-challenge": "c".repeat(64) },
          });
          expect(response.status).toBe(200);
          const replay = await response.text();
          handle = (_request, response) => response.end(replay);
        }
        if (mutation === "unrelated") handle = (_request, response) => response.end("{}");
        if (mutation === "oversize") handle = (_request, response) => response.end("a".repeat(4096));
        if (mutation === "redirect") {
          handle = (_request, response) => {
            response.writeHead(302, { location: "/" });
            response.end();
          };
        }
        const result = await requirePreparedLayoutListenerV1(port, secret, identity, AbortSignal.timeout(6000))
          .then(() => true, () => false);
        const oracle = Boolean(database.query("select ?1 = 'none'").values(mutation)[0]![0]);
        expect(oracle, mutation).toBe(accepted);
        expect(result, mutation).toBe(oracle);
      } finally {
        const closed = new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
        server.closeAllConnections();
        await closed;
      }
    }
  } finally {
    database.close();
  }
});

test("the genuine Vite listener serves the prepared Layout proof", async () => {
  const base = resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!);
  mkdirSync(base, { recursive: true });
  const root = mkdtempSync(join(base, "vite-listener-"));
  const secret = "1".repeat(64);
  const identity = { sourceDigest: "a".repeat(64), activation: { variant: "layout", profile: "release" }, hubOrigin: "http://127.0.0.1:6217" };
  let server: ViteDevServer | undefined;
  try {
    server = await createViteServer({
      root,
      cacheDir: join(root, "cache"),
      configFile: false,
      appType: "custom",
      optimizeDeps: { noDiscovery: true, include: [] },
      plugins: [preparedLayoutListenerPluginV1(secret, identity)],
      server: { host: "127.0.0.1", port: 0, strictPort: true, hmr: false, watch: null },
    });
    await server.listen();
    const port = (server.httpServer!.address() as AddressInfo).port;
    await requirePreparedLayoutListenerV1(port, secret, identity, AbortSignal.timeout(6000));
    await expect(requirePreparedLayoutListenerV1(port, secret, { ...identity, hubOrigin: undefined }, AbortSignal.timeout(6000)))
      .rejects.toThrow("Prepared Layout listener does not match the owned child");
    await expect(requirePreparedLayoutListenerV1(port, "2".repeat(64), identity, AbortSignal.timeout(6000)))
      .rejects.toThrow("Prepared Layout listener does not match the owned child");
  } finally {
    try {
      await server?.close();
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }
});

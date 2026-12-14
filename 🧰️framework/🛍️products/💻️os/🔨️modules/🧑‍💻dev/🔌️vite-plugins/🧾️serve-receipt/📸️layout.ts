import { createHash, createHmac, randomBytes, timingSafeEqual } from "node:crypto";
import type { Plugin } from "vite";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import schema from "./📸️layout.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const;
const hex = /^[a-f0-9]{64}$/u;

type Identity = Readonly<{ sourceDigest: string; activation: unknown; hubOrigin?: string }>;
type Receipt = Readonly<{ version: 1; sourceDigest: string; activationSha256: string; port: number; signature: string }>;

function listenerReceipt(secret: string, nonce: string, identity: Identity, port: number): Receipt {
  const { sourceDigest, activation } = identity;
  if (!hex.test(secret) || !hex.test(nonce) || !hex.test(sourceDigest) || !Number.isInteger(port) || port < 1 || port > 65535) {
    throw Error("Exact prepared Layout listener identity required");
  }
  const activationSha256 = createHash("sha256").update(JSON.stringify(activation)).digest("hex");
  const signature = createHmac("sha256", Buffer.from(secret, "hex"))
    .update(JSON.stringify([protocol.domain, nonce, sourceDigest, activationSha256, port, identity.hubOrigin ?? null]))
    .digest("hex");
  return { version: 1, sourceDigest, activationSha256, port, signature };
}

/** 🪪️ Answers a fresh challenge from the actual Vite listener for a received Layout cut. */
export function preparedLayoutListenerPluginV1(secret: string, identity: Identity): Plugin {
  return {
    name: "semio-prepared-layout-listener",
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        if (request.url !== protocol.path) return next();
        const address = server.httpServer?.address();
        const nonce = request.headers[protocol.header];
        if (request.method !== "GET" || typeof nonce !== "string" || !hex.test(nonce) || !address || typeof address === "string") {
          response.statusCode = 404;
          response.end();
          return;
        }
        const receipt = listenerReceipt(secret, nonce, identity, address.port);
        response.setHeader("content-type", "application/json");
        response.setHeader("cache-control", "no-store");
        response.end(JSON.stringify(receipt));
      });
    },
  };
}

/** 🔏️ Proves that the fixed loopback port belongs to the Vite child holding the same cut and activation. */
export async function requirePreparedLayoutListenerV1(port: number, secret: string, identity: Identity, signal: AbortSignal): Promise<void> {
  const nonce = randomBytes(32).toString("hex");
  const expected = listenerReceipt(secret, nonce, identity, port);
  const response = await fetch(`http://127.0.0.1:${port}${protocol.path}`, {
    headers: { [protocol.header]: nonce },
    redirect: "error",
    signal: AbortSignal.any([signal, AbortSignal.timeout(3000)]),
  });
  const reader = response.body?.getReader();
  if (!reader) throw Error("Prepared Layout listener response required");
  let value: unknown;
  try {
    if (response.status !== 200) throw Error("Prepared Layout listener challenge refused");
    const buffer = Buffer.alloc(protocol.maximumBytes);
    let offset = 0;
    for (;;) {
      const row = await reader.read();
      if (row.done) break;
      if (row.value.byteLength > buffer.length - offset) throw Error("Prepared Layout listener receipt exceeds its bound");
      buffer.set(row.value, offset);
      offset += row.value.byteLength;
    }
    value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(buffer.subarray(0, offset)));
  } finally {
    await reader.cancel();
    reader.releaseLock();
  }
  if (validateJsonSchemaSubset(schema.definitions.Receipt, value, schema).length) {
    throw Error("Closed prepared Layout listener receipt required");
  }
  const actual = value as Receipt;
  if (actual.sourceDigest !== expected.sourceDigest || actual.activationSha256 !== expected.activationSha256 ||
      actual.port !== port || !timingSafeEqual(Buffer.from(actual.signature, "hex"), Buffer.from(expected.signature, "hex"))) {
    throw Error("Prepared Layout listener does not match the owned child");
  }
}

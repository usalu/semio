import { createHash } from "node:crypto";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import schema from "./🔣️.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const;

export type PreparedLayoutReadyV1 = Readonly<{
  version: 1;
  kind: "layout-ready";
  pid: number;
  nonce: string;
  sourceDigest: string;
  profile: "prototype" | "release";
  port: number;
  activationSha256: string;
  hubOrigin?: string;
}>;

export type PreparedLayoutListenerV1 = Readonly<Omit<PreparedLayoutReadyV1, "version" | "kind" | "nonce"> & { origin: string }>;
type Expected = Pick<PreparedLayoutReadyV1, "pid" | "nonce" | "sourceDigest" | "profile" | "activationSha256" | "hubOrigin">;

/** 🌐️ Admits only the canonical loopback address of a retained Hub process. */
export function readPreparedLayoutHubOriginV1(value: unknown): string {
  const refused = () => Error("Canonical loopback Layout Hub origin required");
  if (typeof value !== "string" || validateJsonSchemaSubset(schema.definitions.HubOrigin, value, schema).length) throw refused();
  let url: URL;
  try { url = new URL(value); } catch { throw refused(); }
  if (url.origin !== value || !url.port) throw refused();
  return value;
}

/** 🧾️ Identifies the activation published by the prepared cut owner. */
export function preparedLayoutActivationDigestV1(receipt: unknown): string {
  return createHash("sha256").update(JSON.stringify(receipt)).digest("hex");
}

/** 📤️ Frames readiness separately from the child's ordinary logs. */
export function encodePreparedLayoutReadyV1(value: PreparedLayoutReadyV1): string {
  if (validateJsonSchemaSubset(schema.definitions.Ready, value, schema).length) throw Error("Closed Layout readiness record required");
  if (value.hubOrigin !== undefined) readPreparedLayoutHubOriginV1(value.hubOrigin);
  return protocol.prefix + JSON.stringify(value) + "\n";
}

/** 🪪️ Admits a listener from the exact process, cut, profile and activation selected by its parent. */
export function readPreparedLayoutReadyV1(line: string, expected: Expected): PreparedLayoutListenerV1 | undefined {
  if (!line.startsWith(protocol.prefix)) return undefined;
  if (Buffer.byteLength(line) > protocol.maximumBytes) throw Error("Bounded Layout readiness record required");
  const value: unknown = JSON.parse(line.slice(protocol.prefix.length));
  if (validateJsonSchemaSubset(schema.definitions.Ready, value, schema).length) throw Error("Closed Layout readiness record required");
  const { pid, nonce, sourceDigest, profile, port, activationSha256, hubOrigin } = value as PreparedLayoutReadyV1;
  if (pid !== expected.pid || nonce !== expected.nonce || sourceDigest !== expected.sourceDigest ||
      profile !== expected.profile || activationSha256 !== expected.activationSha256 || hubOrigin !== expected.hubOrigin) {
    throw Error("Layout readiness differs from the owned child and activation");
  }
  if (hubOrigin !== undefined) readPreparedLayoutHubOriginV1(hubOrigin);
  return Object.freeze({ pid, sourceDigest, profile, port, activationSha256, ...(hubOrigin === undefined ? {} : { hubOrigin }), origin: `http://127.0.0.1:${port}` });
}

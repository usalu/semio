import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { readPreparedLayoutHubOriginV1 } from "../../../../📸️cut/📨️layout-ready/🟦️.ts";
import schema from "./🔣️.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const;
type FrameAuthority = Readonly<{ version: 1; pid: number; nonce: string }>;
type SourceAuthority = FrameAuthority & Readonly<{ sourceDigest: string }>;
export type SignedLayoutFixtureFrameV1 =
  | (FrameAuthority & Readonly<{ kind: "hello" }>)
  | (SourceAuthority & Readonly<{ kind: "start"; sourceRoot: string }>)
  | (SourceAuthority & Readonly<{ kind: "hub-ready"; hubOrigin: string }>)
  | (SourceAuthority & Readonly<{ kind: "complete" }>)
  | (SourceAuthority & Readonly<{ kind: "layout-ready"; hubOrigin: string; activationSha256: string; profile: "release" | "prototype"; port: number }>);

function fixtureFrame(value: unknown): SignedLayoutFixtureFrameV1 {
  const kind = value && typeof value === "object" && "kind" in value ? value.kind : undefined;
  if (kind !== "hello" && kind !== "start" && kind !== "hub-ready" && kind !== "layout-ready" && kind !== "complete") throw Error("Closed signed Layout fixture frame required");
  if (validateJsonSchemaSubset(schema.definitions[kind], value, schema).length) throw Error("Closed signed Layout fixture frame required");
  const frame = value as SignedLayoutFixtureFrameV1;
  if ("hubOrigin" in frame) readPreparedLayoutHubOriginV1(frame.hubOrigin);
  return frame;
}

/** 📤️ Frames one signed fixture exchange outside the ordinary process logs. */
export function encodeSignedLayoutFixtureFrameV1(value: SignedLayoutFixtureFrameV1): string {
  const line = protocol.prefix + JSON.stringify(fixtureFrame(value)) + "\n";
  if (Buffer.byteLength(line) > protocol.maximumBytes) throw Error("Bounded signed Layout fixture frame required");
  return line;
}

/** 🪪️ Checks the exact process, nonce and captured cut of a fixture message. */
export function readSignedLayoutFixtureFrameV1<K extends SignedLayoutFixtureFrameV1["kind"]>(
  line: string,
  kind: K,
  expected: Readonly<{ pid: number; nonce?: string; sourceDigest?: string }>,
): Extract<SignedLayoutFixtureFrameV1, { kind: K }> | undefined {
  if (!line.startsWith(protocol.prefix)) return undefined;
  if (Buffer.byteLength(line) > protocol.maximumBytes) throw Error("Bounded signed Layout fixture frame required");
  const value = fixtureFrame(JSON.parse(line.slice(protocol.prefix.length)));
  if (value.kind !== kind || value.pid !== expected.pid ||
      (expected.nonce !== undefined && value.nonce !== expected.nonce) ||
      (expected.sourceDigest !== undefined && (!("sourceDigest" in value) || value.sourceDigest !== expected.sourceDigest))) {
    throw Error("Signed Layout fixture frame differs from its owned process or cut");
  }
  return Object.freeze(value) as Extract<SignedLayoutFixtureFrameV1, { kind: K }>;
}

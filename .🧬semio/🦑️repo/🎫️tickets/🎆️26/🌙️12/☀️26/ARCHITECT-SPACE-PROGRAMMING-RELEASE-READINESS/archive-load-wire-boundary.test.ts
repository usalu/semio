import { expect, test } from "bun:test";
import protobuf from "protobufjs/minimal";
import { resolve } from "node:path";

const root = process.cwd();
const channel = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel");
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const { encodeAppFrame, decodeAppFrame } = await import(resolve(root, "🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts"));
const { states, invalid } = await Bun.file(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🧫️document-archive-load-host/wire-states.json")).json() as {
  states: Array<"pending" | "running" | "ready" | "cancelled" | "fault">;
  invalid: number[];
};
const packet = (state: number) => protobuf.Writer.create().uint32(27).uint64(16).uint64(8)
  .uint32(state).uint64(9).uint64(12).uint64(3).bytes(Uint8Array.of()).finish();

test("archive load state tags retain their binary representation", () => {
  for (const [tag, state] of states.entries()) {
    const frame = {
      DocumentArchiveLoad: {
        in_reply_to: 16,
        status: { operation: 8, state, completed: 9, total: 12, ahead: 3, fault: [] },
      },
    };
    expect(encodeAppFrame(frame)).toEqual(packet(tag));
    expect(decodeAppFrame(packet(tag))).toEqual(frame);
  }
  for (const tag of invalid) {
    const bytes = packet(0);
    bytes[3] = tag;
    expect(() => decodeAppFrame(bytes)).toThrow();
  }
});

test("app channel production and test closures fit their authored source boundary", async () => {
  const manifestDirectory = resolve(channel, "📦️packages/🦀️rust");
  const read = async (path: string) => {
    const file = Bun.file(path);
    return await file.exists() ? file.bytes() : null;
  };
  const manifest = await Bun.file(resolve(manifestDirectory, "Cargo.toml")).text();
  const maxLines = Number(manifest.match(/^maxActiveLines = (\d+)$/mu)?.[1]);
  expect(maxLines).toBe(4000);
  for (const cfg of [[], ['feature="testkit"', "test"]]) {
    const files = await readRustSourceClosureV1([resolve(channel, "🦀️.rs")], root, cfg, read, {
      manifestDirectory, generated: () => {},
    }, undefined, false);
    expect(rustSourceCountsV1(files).lines).toBeLessThanOrEqual(maxLines);
  }
});

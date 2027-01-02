import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import vectors from "./bim-pane-render-pack.vectors.json";
import schema from "./bim-pane-render-pack.schema.json";

const dir = new URL("./🗑️generated/bim-pane-native-actor-candidate/", import.meta.url);
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Row = { path: string; before: string | null; after: string };
const proof = readFileSync(new URL("review.json", dir));
expect(sha(proof)).toBe("c39cd7f151d3d564eb9c6c108d20753f63e998d151f6f4c795ff03a3bdfe8b13");
const review = JSON.parse(proof.toString()) as { changes: Row[]; sourcePin: string };
const anchor = readFileSync(new URL("../bim-candidate-source-1625.json", dir));
const { root } = JSON.parse(anchor.toString()) as { root: string };
const read = (suffix: string) => {
  const match = review.changes.filter(row => row.path.endsWith(suffix));
  expect(match, suffix).toHaveLength(1);
  const bytes = readFileSync(new URL(match[0]!.after, dir));
  expect(sha(bytes), suffix).toBe(match[0]!.after);
  return bytes.toString();
};

test("the native pack review verifies all frozen preimages and shares one Actor proof model", () => {
  expect(sha(anchor)).toBe(review.sourcePin);
  expect(review.changes).toHaveLength(35);
  for (const row of review.changes) {
    const bytes = readFileSync(new URL(row.after, dir));
    expect(sha(bytes), row.path).toBe(row.after);
    if (row.before !== null) expect(sha(readFileSync(root + "/" + row.path)), row.path).toBe(row.before);
  }
  expect(review.changes.filter(row => row.path.endsWith("/pane-render.rs")).map(row => row.path))
    .toEqual(["🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/pane-render.rs"]);
  expect(read("/🔨️modules/🎠️kernel/🦀️.rs")).toContain("pub use semio_framework_actor::instance_lifetime::{PaneRefreshRequest, PaneRenderOutcome");
  expect(read("/📨️shard-frame-and-budget-bridge/🦀️.rs")).toContain("pane_render_outcome: result.pane_render_outcome");
  expect(read("/🧠️wasmtime-node-host/🦀️.rs")).toContain("pane_render_outcome: result.pane_render_outcome");
  expect(read("/🧮️kernel-core/🦀️.rs")).toContain("pane_render_outcome: result.pane_render_outcome");
  const frame = read("/📊️shard-outcome-and-loop-state/🦀️.rs");
  expect(frame).toContain(`const SHARD_PANE_TURN_TAG: u8 = ${schema.shardTurnTag};`);
  expect(frame).toContain("write_u8(out, SHARD_PANE_TURN_TAG)");
  expect(frame).toContain("SHARD_PANE_TURN_TAG =>");
  expect(frame).not.toContain("            0 => {\n                let result = semio_framework_actor::TurnResult::pack_decode");
});

test("schema-driven bytes agree with the independent Python struct oracle", () => {
  const answers = vectors.map(row => {
    const chunks: Buffer[] = [Buffer.from([row.tag])];
    if (row.request) {
      const fields: Record<string, number|string> = row.request;
      for (const [name, shape] of schema.request) {
        const value = fields[name]!;
        if (shape === "u64le") {
          const field = Buffer.alloc(8);
          field.writeBigUInt64LE(BigInt(value), 0);
          chunks.push(field);
        } else if (shape === "u32le") {
          const field = Buffer.alloc(4);
          field.writeUInt32LE(Number(value), 0);
          chunks.push(field);
        } else {
          const valueBytes = Buffer.from(String(value), "utf8"), size = Buffer.alloc(2);
          expect(valueBytes.length).toBeLessThanOrEqual(schema.maximumTargetUtf8Bytes);
          size.writeUInt16LE(valueBytes.length, 0);
          chunks.push(size, valueBytes);
        }
      }
      if (row.revision !== undefined) {
        const field = Buffer.alloc(16);
        field.writeBigUInt64LE(BigInt(row.revision), 0);
        field.writeBigUInt64LE(BigInt(row.patchSequence!), 8);
        chunks.push(field);
      }
    }
    return { name: row.name, hex: Buffer.concat(chunks).toString("hex") };
  });
  const locate = (name: string) => fileURLToPath(new URL(name, import.meta.url));
  const result = Bun.spawnSync({ cmd: ["repo", "tools", "exec", "--light", "python", "--",
    locate("bim-pane-render-pack-oracle.py"), locate("bim-pane-render-pack.vectors.json")],
    stdout: "pipe", stderr: "pipe", env: { ...process.env, SEMIO_LANGUAGE: "en" } });
  expect(result.exitCode, result.stderr.toString()).toBe(0);
  const encoded = result.stdout.toString().split("\n").find(line => line.startsWith('[{"name"'));
  expect(JSON.parse(encoded!)).toEqual(answers);
  expect(answers.map(row => row.hex.length / 2)).toEqual([1, 54, 180, 197, 581]);
});

test("the actor reader bounds lengths before copying and phase precedes writer effects", () => {
  const pack = read("/🚪️lifetime/pane-render-pack.rs");
  expect(pack.indexOf("length > MAX_TARGET_BYTES")).toBeLessThan(pack.indexOf("Ok(text.to_owned())"));
  expect(pack.indexOf("value.validate().map_err")).toBeLessThan(pack.indexOf("pack::write_u8(out, tag)"));
  const turn = read("/📬️turn-result-and-mailbox/🦀️.rs");
  expect(turn).toContain("instance_lifetime::unpack_pane_render_outcome(bytes, pos).await?");
  expect(turn).toContain("result.validate_pane_render_outcome()?");
  expect(read("/🚪️lifetime/pane-render-pack.test.rs")).toContain("for length in [1, 127, 128, 512]");
});

import { createHash } from "node:crypto";
import { posix, win32 } from "node:path";
import { expect, test } from "../../../../../🧪️test/🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with { type: "json" };
import { planNodeNativeAddonV1 } from "../../🟦️.ts";
import vectors from "./wire.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const;
const policy = schema.definitions.Linker.properties;
const source = Buffer.from(vectors.source);
const plan = (wire: string, platform: string = process.platform) => planNodeNativeAddonV1({
  platform, arch: "x64", env: { [protocol.addon.environment.linker]: wire }, home: "/home/dev", source: "/src.rs",
}, source);

function nodeLinker(wire: string, platform: string): string | null {
  let value: unknown;
  try { value = JSON.parse(wire); } catch { return null; }
  if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
  const { version, command, arguments: args } = value as Record<string, unknown>;
  const text = (input: unknown): input is string => typeof input === "string" && input.length > 0
    && input.length <= policy.command.maxLength && !/[\x00-\x1f\x7f]/u.test(input);
  const path = platform === "win32" ? win32 : posix;
  if (Object.keys(value).sort().join(",") !== "arguments,command,version" || version !== 1
      || !text(command) || !path.isAbsolute(command) || !Array.isArray(args)
      || args.length > policy.arguments.maxItems || !args.every(text)) return null;
  return JSON.stringify({ version, command, arguments: args });
}

test("native linker wire and digest match Node JSON and path semantics", () => {
  for (const row of vectors.cases) {
    const canonical = nodeLinker(row.wire, row.platform);
    expect(canonical, row.name).toBe(row.canonical);
    const nativePathFamily = (row.platform === "win32") === (process.platform === "win32");
    if (canonical === null || !("key" in row)) {
      if (nativePathFamily) expect(() => plan(row.wire, row.platform), row.name).toThrow();
      continue;
    }
    const target = protocol.targets.find(target => target.platform === row.platform && target.arch === "x64")!;
    const digest = createHash("sha256").update(source).update("\0")
      .update(JSON.stringify([protocol.version, protocol.compiler.arguments, target.linkArguments, JSON.parse(canonical)]))
      .digest("hex").slice(0, protocol.addon.digestCharacters);
    expect(`${row.platform}-x64-${digest}`, row.name).toBe(row.key);
    if (nativePathFamily) expect(plan(row.wire, row.platform).key, row.name).toBe(row.key);
  }
});

test("native linker limits count UTF-16 code units", () => {
  const maximum = policy.command.maxLength, maxItems = policy.arguments.maxItems;
  const command = `/${"x".repeat(maximum - 1)}`, argument = "🧰".repeat(maximum / 2);
  const wire = (command: string, args: string[]) => JSON.stringify({ command, arguments: args, version: 1 });
  const accepted = wire(command, [argument]), padded = accepted.padEnd(32768, "\t");
  for (const input of [accepted, padded, wire("/bin/ld", Array(maxItems).fill("x"))]) expect(plan(input).linker).toBeDefined();
  for (const input of [padded + " ", wire(command + "x", []), wire("/bin/ld", [argument + "🧰"]),
    wire("/bin/ld", Array(maxItems + 1).fill("x"))]) expect(() => plan(input)).toThrow();
});

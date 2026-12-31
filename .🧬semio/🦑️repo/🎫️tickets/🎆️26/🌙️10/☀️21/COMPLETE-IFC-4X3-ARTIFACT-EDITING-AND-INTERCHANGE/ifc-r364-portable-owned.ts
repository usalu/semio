/** 🌍 Relocates R364 retained-label helpers from the ticket into their source owners. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve, sep } from "node:path";
import { readR364ReleaseSource } from "./ifc-r364-release-source.ts";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";
import sources from "./ifc-r364-source-postimages.json";

const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const pick = (file: string) => resolve(sources.find(entry => entry.file.endsWith("/" + file))!.file);
const app = pick("app.ts"), edition = pick("edition.ts"), owner = pick("name-owner.ts");
const prototype = dirname(app), details = dirname(owner);
const helpers = [
  ["native-private-label-session-bridge.ts", resolve(prototype, "held-label-session.ts"),
    "23e76f9df7ba31035dff86a28ff3aaab367afb1d54e6c56aaeb7825b0f5fbe86", edition, 1],
  ["native-private-label-equivalence-core.ts", resolve(details, "held-label-equivalence.ts"),
    "eacdad06ea12e6b7b246b734c2ddff1ad1a6a8b0b123f130898963956df69bc0", owner, 2],
  ["native-private-label-source-scan.ts", resolve(details, "held-label-source.ts"),
    "f959c4bb9dfc95f3516eb6ec0211381c446689e743ead0c32068ba89e33d19f3", owner, 1],
] as const;

const specifier = (from: string, to: string) => {
  const relativePath = relative(dirname(from), to).split(sep).join("/");
  return relativePath.startsWith("../") ? relativePath : "./" + relativePath;
};

/** 🧩 Produces source-owned companion imports without changing the label algorithms. */
export async function r364PortableOwnedSource(): Promise<Map<string, string>> {
  const overlay = await readR364ReleaseSource();
  for (const [file, target, digest, caller, uses] of helpers) {
    const original = resolve(import.meta.dirname, file);
    let source = readFileSync(original, "utf8");
    assert.equal(sha(source), digest, file);
    source = source.replace("Ticket-only ", "");
    if (file === "native-private-label-source-scan.ts") {
      const imports = [...source.matchAll(/ from "([^"]+)"[;]/gu)];
      assert.equal(imports.length, 2);
      for (const [statement, ref] of imports) {
        const dependency = resolve(import.meta.dirname, ref!);
        assert.ok(existsSync(dependency), dependency);
        source = source.replace(statement, ` from "${specifier(target, dependency)}";`);
      }
    }
    const before = " from " + JSON.stringify(original);
    const callerSource = overlay.get(caller)!;
    assert.equal(callerSource.split(before).length, uses + 1, file);
    overlay.set(caller, callerSource.replaceAll(before, " from " + JSON.stringify(specifier(caller, target))));
    overlay.set(target, source);
  }
  return overlay;
}

if (import.meta.main) {
  const updates = await r364PortableOwnedSource();
  const plan = [...updates].map(([file, text]) => ({
    file: relative(process.cwd(), file), before: existsSync(file) ? sha(readFileSync(file, "utf8")) : null,
    after: sha(text), bytes: Buffer.byteLength(text),
  }));
  await standaloneReleaseCommand({
    app, html: resolve(prototype, "index.html"), build: resolve(prototype, "build.ts"),
    scope: "ifc-standalone-r364-local-source-ownership", updates, plan, planFile: "ifc-standalone-r365-plan.json",
  });
}

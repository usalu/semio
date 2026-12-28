/** 📦️ Verifies that the public catalogue points at installed extension bridges. */
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../🗑️generated/site-session-test");
const instance = join(root, "instance");
const session = join(root, "session"), stage = join(root, "stage");
const env = { ...process.env, BOOT_LIVE_ROOT: root, BOOT_INSTANCE: instance, SITE_SESSION: session, SITE_STAGE: stage };
const catalog = join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const { entries, expected } = await Bun.file(join(here, "fixtures/pages-extension-session.json")).json();
try {
  mkdirSync(catalog, { recursive: true });
  for (const { directoryName, built, installed } of entries) {
    for (const [present, directory] of [[built, "modules"], [installed, "extensions"]]) {
      if (!present) continue;
      const module = join(instance, directory, directoryName);
      mkdirSync(module, { recursive: true });
      writeFileSync(join(module, "🌉️bridge.js"), "export {};");
      writeFileSync(join(module, "component.core.wasm"), Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0));
    }
  }
  writeFileSync(join(catalog, "🔌️plugins.json"), JSON.stringify(entries.map(row => ({ ...row, dependsOn: [] }))));
  writeFileSync(join(catalog, "🎠️playgrounds.json"), "[]");
  const child = Bun.spawn([process.execPath, join(here, "publish-site.ts"), "session"], {
    env,
    stderr: "inherit",
    stdout: "inherit",
  });
  assert.equal(await child.exited, 0);
  const { PLAYGROUND_SESSION } = await import(join(session, "session.ts"));
  assert.deepEqual(PLAYGROUND_SESSION.plugins.map(entry => entry.moduleUrl), expected);
  const fonts = join(root, "🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts");
  mkdirSync(fonts, { recursive: true });
  writeFileSync(join(fonts, "NotoOFL.txt"), "SIL OPEN FONT LICENSE Version 1.1");
  mkdirSync(stage);
  writeFileSync(join(stage, "index.html"), "<html></html>");
  const packageBuild = Bun.spawn([process.execPath, join(here, "publish-site.ts"), "native-input"], { env, stderr: "inherit", stdout: "inherit" });
  assert.equal(await packageBuild.exited, 0);
  assert.deepEqual(readdirSync(join(stage, "🔌️plugin-modules")).filter(name => name !== "🪞️vendor"), ["cad"]);
  assert.deepEqual(readdirSync(join(stage, "🧩️extension-modules")).sort(), ["installed-only", "ready"]);
  for (const route of expected) {
    assert.ok(existsSync(join(stage, route)), route);
    assert.ok(existsSync(join(stage, dirname(route), "🧾️receipt.json")), route);
  }
  console.log("Published session exposes only live CAD and installed CAD extensions.");
} finally {
  rmSync(root, { recursive: true, force: true });
}

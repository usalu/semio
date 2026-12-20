import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, lstatSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const processRoot = resolve(workspace, "🧰️framework/🔨️modules/🏃️process");
const storage = join(processRoot, "📦️artifacts/🏗️native-build/💾️storage/🍎️image");
const budget = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
const { receiveOrOpenScriptProcessInvocationV1, createIssuedResourceControlV1 } = await import(join(processRoot, "🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const { withResourceLeases } = await import(join(processRoot, "🔒️leases/🟦️.ts"));
const { repositoryLeaseDirectoryV1 } = await import(budget);
const { createNativeImageExecRunnerV1 } = await import(join(storage, "🔁️detach/🟦️.ts"));
const { detachStrandedNativeImageV1 } = await import(join(storage, "🔗️attach/🟦️.ts"));
const { nativeImageInformationV1 } = await import(join(storage, "📥️information/🟦️.ts"));

assert.equal(process.platform, "darwin");
const directory = resolve(workspace, ".cache/b/o");
const image = join(directory, "fixed.dmg");
const mount = join(directory, "m");
const apply = process.argv.includes("--apply");
await receiveOrOpenScriptProcessInvocationV1(process.env, "semio-mcp:implementation-recovery", async invocation => {
  const control = createIssuedResourceControlV1(invocation, "semio-mcp:detach-unmounted-implementation", 30_000);
  await withResourceLeases({ directory: repositoryLeaseDirectoryV1(workspace), control, signal: control.signal, timeoutMs: 0,
    resources: [{ resource: `native-fixed-image:${directory}`, mode: "exclusive" }],
  }, async () => {
    assert.equal(realpathSync(directory), directory);
    const backing = lstatSync(image);
    assert(backing.isFile() && backing.uid === process.getuid?.());
    assert.equal(lstatSync(mount).dev, backing.dev, "The implementation volume is mounted");
    assert(!existsSync(join(directory, "image.json")), "A persistent image receipt is present");
    const run = createNativeImageExecRunnerV1({ timeout: 5000, signal: control.signal });
    const read = async () => {
      const inventory = nativeImageInformationV1(await run("hdiutil", ["info", "-plist"]));
      return (inventory.images as Array<Record<string, unknown>>).filter(row => row["image-path"] === image);
    };
    const rows = await read();
    assert.equal(rows.length, 1, "Expected one kernel association for this exact cache image");
    const entities = rows[0]["system-entities"] as Array<Record<string, string>>;
    assert(entities.length > 0 && entities.every(entity => !entity["mount-point"]));
    const devices = entities.map(entity => entity["dev-entry"]).filter(device => /^\/dev\/disk[0-9]+(?:s[0-9]+)?$/u.test(device));
    assert(devices.length > 0);
    const paths = [image, mount, ...devices, ...devices.map(device => device.replace("/dev/disk", "/dev/rdisk"))];
    const open = spawnSync("lsof", ["-nP", "-Fn"], { encoding: "utf8", timeout: 15_000, maxBuffer: 32 * 1024 * 1024 });
    assert.equal(open.status, 0, "Unable to read open handles");
    const occupied = open.stdout.split("\n").some(line => paths.some(path => line === `n${path}` || line.startsWith(`n${path}/`)));
    assert(!occupied, "The cache path or one of its kernel devices is in use");
    assert.deepEqual(await read(), rows, "The kernel association changed during inspection");
    if (apply) {
      assert(await detachStrandedNativeImageV1(run, image), "Plain detach did not release this exact cache image");
      assert.deepEqual(await read(), [], "The exact kernel association remains");
    }
    console.log(JSON.stringify({ image, devices, detached: apply }));
  });
});

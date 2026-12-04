import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { componentFileSha256, exactComponentInput } from "./exact-component-input.mjs";

const [emitterPath, componentPath, componentHash, outputName, emitterHash] = process.argv.slice(2);
assert.match(componentHash ?? "", /^[a-f0-9]{64}$/u);
assert.match(emitterHash ?? "", /^[a-f0-9]{64}$/u);
assert.match(outputName ?? "", /^[a-z0-9-]+$/u);

const emitter = resolve(emitterPath);
const component = resolve(componentPath);
assert.equal(await componentFileSha256(emitter), emitterHash);
assert.equal(await componentFileSha256(component), componentHash);
const out = resolve(fileURLToPath(new URL("./🗑️generated/" + outputName + "/", import.meta.url)));
await mkdir(out);
const result = Bun.spawn([emitter, "describe", component, "--out", out], { stdout: "inherit", stderr: "inherit" });
assert.equal(await result.exited, 0, "the native emitter must describe the selected raw component");
const { identity: exact } = await exactComponentInput(component, out);
assert.equal(exact.component, componentHash, "the selected raw component changed");
assert.equal(await componentFileSha256(emitter), emitterHash, "the pinned descriptor emitter changed");
await Bun.write(join(out, "component-input.json"), JSON.stringify({ ...exact, emitterSha256: emitterHash }));
console.log(JSON.stringify({ ...exact, out }));

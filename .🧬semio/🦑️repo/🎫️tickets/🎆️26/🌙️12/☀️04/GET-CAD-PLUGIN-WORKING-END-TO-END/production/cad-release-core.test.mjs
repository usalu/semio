/** 🧪️ Uses a second gzip/wasm implementation to exercise five private release core identities. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { gzipSync, gunzipSync } from "node:zlib";
import Ajv from "ajv";
import nativeSchema from "./cad-native-roster.schema.json" with { type: "json" };
import cases from "./cad-release-core-cases.json" with { type: "json" };
import components from "./cad-release-components.json" with { type: "json" };

const release = "abcdef012345";
const validate = new Ajv({ strict: true }).compile(nativeSchema);
const root = resolve(import.meta.dirname, "../🗑️generated");
const scripts = ["repo", "tools", "exec", "--light", "python", "--", "-I", join(import.meta.dirname, "verify-cad-native-site.py")];
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
mkdirSync(root, { recursive: true });
const fixture = mkdtempSync(join(root, "c-"));
try {
  for (const [index, { case: kind, accepted }] of cases.entries()) {
    const stage = join(fixture, String(index), "s");
    const roster = {version: 1, sourceCutSha256: "1".repeat(64), components: []};
    const rosterPath = join(fixture, String(index), "native.json");
    const releaseGzip = ["release-gzip", "substituted-gzip", "foreign-component-receipt", "unlisted-secondary-core"].includes(kind);
    const files = [];
    const parts = [];
    const put = (base, name, bytes) => {
      mkdirSync(dirname(join(base, name)), { recursive: true });
      writeFileSync(join(base, name), bytes);
    };
    const write = (name, data) => {
      const bytes = Buffer.from(data);
      put(stage, name, bytes);
      files.push({ path: name, bytes: bytes.length, sha256: sha(bytes) });
    };
    const entry = `r/${release}/entry.js`;
    write("index.html", `<script src="/${entry}"></script>`);
    write("404.html", "Missing");
    write(".nojekyll", "");
    write(entry, "");
    put(stage, "CNAME", "cad.semio-tech.com\n");
    const manifest = { version: 1, release, documentStorage: "application", entries: ["/" + entry], files: [] };
    const last = Object.keys(components).at(-1);
    for (const [id, { directory, extends: parent, package: name, packageId }] of Object.entries(components)) {
      const core = name.replaceAll("-", "_") + ".core.wasm";
      const path = `r/${release}/${parent ? "🧩️extension-modules" : "🔌️plugin-modules"}/${directory}/${core}`;
      const label = Buffer.from(id);
      const input = Buffer.concat([Buffer.from([0, 97, 115, 109, 1, 0, 0, 0, 0, label.length + 1, label.length]), label]);
      assert.equal(WebAssembly.validate(input), true);
      const directoryPath = dirname(path);
      const base = name.replaceAll("-", "_");
      const rawComponentSha256 = sha(id + " component");
      const componentReceipt = JSON.stringify({schema: "semio.plugin.component-receipt/v1", pluginId: id,
        packageId, profile: "release", wasmSha256: rawComponentSha256});
      const componentPin = {pluginId: id, lockSha256: sha(id + " lock"), componentReceiptSha256: sha(componentReceipt),
        rawComponentSha256, cores: [{path: core, bytes: input.length, sha256: sha(input)}]};
      const packed = id === last && ["substituted-extension", "substituted-gzip"].includes(kind) ? Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]) : input;
      const packedCores = [{path: core, bytes: packed.length, sha256: sha(packed)}];
      roster.components.push(componentPin);
      if (id === last && kind === "missing-extension") continue;
      if (!parent || id === last && kind === "unlisted-secondary-core") {
        const secondaryName = base + ".core2.wasm";
        const secondary = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);
        const actual = kind === "substituted-raw-secondary" ? input : secondary;
        const secondaryProof = {path: secondaryName, bytes: secondary.length, sha256: sha(secondary)};
        const secondaryPath = `${directoryPath}/${secondaryName}`;
        if (!parent) {
          write(secondaryPath + (releaseGzip ? ".gz.bin" : ""), releaseGzip ? gzipSync(actual) : actual);
          componentPin.cores.push(secondaryProof);
          packedCores.push(secondaryProof);
        } else {
          write(secondaryPath + ".gz.bin", gzipSync(secondary));
        }
      }
      if (releaseGzip) {
        const receipt = id === last && kind === "foreign-component-receipt" ? componentReceipt + "\n" : componentReceipt;
        write(directoryPath + "/🧾️receipt.json", receipt);
        write(directoryPath + "/🧾️transpile.json", JSON.stringify({version: 1, profile: "release",
          componentReceiptSha256: sha(receipt), rawComponentSha256, optimization: "omitted", optimized: [],
          transpile: {key: {tools: {base}}, files: packedCores}}));
      }
      const compressed = gzipSync(packed);
      assert.deepEqual(gunzipSync(compressed), packed);
      const part = `r/${release}/semio-parts/${sha(compressed)}.gzpart`;
      write(part, compressed);
      parts.push(part);
      const row = {
        path: "/" + (id === last && kind === "wrong-extension-route" ? path.replace(directory, "incorrect") : path).split("/").map(encodeURIComponent).join("/") + (releaseGzip ? ".gz.bin" : ""),
        type: releaseGzip ? "application/octet-stream" : "application/wasm",
        ...(releaseGzip && {encoding: "identity"}),
        bytes: releaseGzip ? compressed.length : packed.length, sha256: sha(releaseGzip ? compressed : packed),
        load: parent && !(id === last && kind === "eager-extension") ? "on-demand" : "startup",
        parts: [{ path: "/" + part, bytes: compressed.length }],
      };
      manifest.files.push(row);
      if (id === last && kind === "duplicate-extension") manifest.files.push(row);
    }
    write("semio-site.json", JSON.stringify(manifest));
    put(stage, ".static-site.json", JSON.stringify({ version: 1, host: "cad.semio-tech.com", release, files }));
    if (kind === "tampered-part") put(stage, parts.at(-1), "changed");
    if (kind === "absent-native-model") roster.components.pop();
    assert.equal(validate(roster), kind !== "absent-native-model");
    put(dirname(rosterPath), "native.json", JSON.stringify(roster));
    if (["substituted-gzip", "foreign-component-receipt", "substituted-raw-secondary"].includes(kind)) {
      const internal = spawnSync(scripts[0], [...scripts.slice(1), stage, "--require-extensions"], { encoding: "utf8" });
      assert.equal(internal.status, 0, `The replacement remains internally consistent: ${internal.stderr}`);
    }
    const verdict = spawnSync(scripts[0], [...scripts.slice(1), stage, "--native-roster", rosterPath], { encoding: "utf8" });
    assert.equal(verdict.status === 0, accepted, `${kind}: ${verdict.stdout}\n${verdict.stderr}`);
    if (accepted) {
      const proof = JSON.parse(verdict.stdout.trim().split("\n").find(line => line.startsWith("{")));
      assert.equal(Object.keys(proof.extensions).length, 4);
      assert.equal(proof.nativeRosterSha256, sha(JSON.stringify(roster)));
    }
    console.log(kind, accepted ? "accepted" : "rejected");
  }
} finally {
  rmSync(fixture, { recursive: true, force: true });
}

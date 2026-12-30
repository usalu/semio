/** 🧪️ Uses a second gzip/wasm implementation to exercise five private release core identities. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { gzipSync, gunzipSync } from "node:zlib";
import cases from "./cad-release-core-cases.json" with { type: "json" };
import components from "./cad-release-components.json" with { type: "json" };

const release = "abcdef012345";
const root = resolve(import.meta.dirname, "../🗑️generated");
const scripts = ["repo", "tools", "exec", "--light", "python", "--", "-I", join(import.meta.dirname, "verify-cad-native-site.py")];
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
mkdirSync(root, { recursive: true });
const fixture = mkdtempSync(join(root, "c-"));
try {
  for (const [index, { case: kind, accepted }] of cases.entries()) {
    const stage = join(fixture, String(index), "s");
    const modules = join(fixture, String(index), "m");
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
    for (const [id, { directory, extends: parent, package: name }] of Object.entries(components)) {
      const core = name.replaceAll("-", "_") + ".core.wasm";
      const path = `r/${release}/${parent ? "🧩️extension-modules" : "🔌️plugin-modules"}/${directory}/${core}`;
      const label = Buffer.from(id);
      const input = Buffer.concat([Buffer.from([0, 97, 115, 109, 1, 0, 0, 0, 0, label.length + 1, label.length]), label]);
      assert.equal(WebAssembly.validate(input), true);
      put(modules, `${directory}/${core}`, input);
      if (id === last && kind === "missing-extension") continue;
      const packed = id === last && kind === "substituted-extension" ? Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]) : input;
      const compressed = gzipSync(packed);
      assert.deepEqual(gunzipSync(compressed), packed);
      const part = `r/${release}/semio-parts/${sha(compressed)}.gzpart`;
      write(part, compressed);
      parts.push(part);
      const row = {
        path: "/" + (id === last && kind === "wrong-extension-route" ? path.replace(directory, "incorrect") : path).split("/").map(encodeURIComponent).join("/"),
        type: "application/wasm", bytes: packed.length, sha256: sha(packed),
        load: parent && !(id === last && kind === "eager-extension") ? "on-demand" : "startup",
        parts: [{ path: "/" + part, bytes: compressed.length }],
      };
      manifest.files.push(row);
      if (id === last && kind === "duplicate-extension") manifest.files.push(row);
    }
    write("semio-site.json", JSON.stringify(manifest));
    put(stage, ".static-site.json", JSON.stringify({ version: 1, host: "cad.semio-tech.com", release, files }));
    if (kind === "tampered-part") put(stage, parts.at(-1), "changed");
    const verdict = spawnSync(scripts[0], [...scripts.slice(1), stage, "--modules", modules], { encoding: "utf8" });
    assert.equal(verdict.status === 0, accepted, `${kind}: ${verdict.stdout}\n${verdict.stderr}`);
    if (accepted) assert.equal(Object.keys(JSON.parse(verdict.stdout.trim().split("\n").find(line => line.startsWith("{"))).extensions).length, 4);
    console.log(kind, accepted ? "accepted" : "rejected");
  }
} finally {
  rmSync(fixture, { recursive: true, force: true });
}

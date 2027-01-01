"""🔬️ Exercise the real staging packer and independent Pages verifier on a tiny controlled distribution."""

import gzip
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
inventory = runpy.run_path(str(ticket / "verify-pages-inventory-dec28.py"))
inspect = inventory["inspect"]

with tempfile.TemporaryDirectory(prefix="d", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    source, output, issued = root / "vite", root / "pack", root / "issued"
    runtime = source / "🔌️plugin-modules/🖍️draw"
    runtime.mkdir(parents=True)
    issued.mkdir()

    base = "semio_hub_draw_component"
    core = bytes.fromhex("0061736d01000000")
    core_name = base + ".core.wasm"
    core_digest = hashlib.sha256(core).hexdigest()
    workspace = root / "w"
    source_path = "✏️s/🔌️plugins/🖍️draw/🏭️component/🦀️.rs"
    original_source = workspace / source_path
    original_source.parent.mkdir(parents=True)
    original_source.write_bytes(b"fn draw() {}")
    frontend_paths = tuple(json.loads((ticket / "draw-release-required-sources.json").read_text())["vite"])
    names = tuple(f"value{index}" for index in range(len(frontend_paths)))
    import_rows = []
    for number, (path, name) in enumerate(zip(frontend_paths, names, strict=True)):
        target = workspace / path
        assert len(str(target)) <= 256, f"Fixture path exceeds 256 characters: {target}"
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.suffix == ".json":
            target.write_text(json.dumps(number), encoding="utf-8")
            import_rows.append(f'import {name} from "./{path}";')
        elif target.suffix == ".html":
            target.write_text(f"<!doctype html><title>Draw fixture {number}</title>", encoding="utf-8")
            import_rows.append(f'import {name} from "./{path}?raw";')
        else:
            assert target.suffix in (".ts", ".tsx"), f"Unexpected Draw fixture input format: {target.suffix}"
            target.write_text(f"export const {name} = {number};", encoding="utf-8")
            import_rows.append(f'import {{ {name} }} from "./{path}";')
    imports = "\n".join(import_rows)
    (workspace / "feature.ts").write_text("export const fixtureFeature = \"Draw fixture\";")
    imports += '\nimport { fixtureFeature } from "./feature.ts";'
    (workspace / "entry.ts").write_text(imports + '\nimport "./fixture.css";\ndocument.body.textContent = fixtureFeature + String(' + " + ".join(names) + ');')
    (workspace / "worker.ts").write_text('import { message } from "./worker-dep.ts"; self.postMessage(message);')
    (workspace / "worker-dep.ts").write_text('export const message = "Draw worker";')
    (workspace / "later.ts").write_text('export const marker = "Lazy Draw fixture";')
    with (workspace / "entry.ts").open("a") as entry:
        entry.write('\nimport worker from "./worker.ts?worker&url"; document.body.dataset.worker = worker;')
        entry.write('\nwindow.addEventListener("fixture-open", () => import("./later.ts").then(module => console.log(module.marker)));')
    (workspace / "fixture.css").write_text('@import "./palette.css"; body { outline-style: solid; }')
    (workspace / "palette.css").write_text("body { color: #141414; }")
    (workspace / "index.html").write_text('<html><head><title>Launcher fixture</title></head><body><script type="module" src="/entry.ts"></script></body></html>')
    source_rows = [[source_path, hashlib.sha256(original_source.read_bytes()).hexdigest()]]
    tree_digest = hashlib.sha256(json.dumps(source_rows, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    receipt = (json.dumps({
        "schema": "semio.plugin.component-receipt/v1", "pluginId": "draw", "packageId": "semio:draw",
        "profile": "release", "target": "wasm32-wasip2", "wasmSha256": core_digest, "wasmBytes": len(core),
        "semanticDescriptorSha256": core_digest, "toolchain": f"rustc 1.94.0 ({'a' * 40})",
        "sourceTreeDigest": tree_digest, "provenanceSha256": core_digest,
    }, indent=2) + "\n").encode()
    binding = f"export const instantiate = getCoreModule => getCoreModule('{core_name}');".encode()
    proof_path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🧫️fixtures/🔣️.json")
    proof = json.loads(proof_path.read_text())
    proof.update(optimization="omitted", optimized=[], rawComponentSha256=core_digest, componentReceiptSha256=hashlib.sha256(receipt).hexdigest())
    proof["transpile"]["key"]["tools"]["base"] = base
    key = json.dumps(proof["transpile"]["key"], sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()
    proof["transpile"]["digest"] = hashlib.sha256(key).hexdigest()
    proof["transpile"]["files"] = [
        {"path": core_name, "bytes": len(core), "sha256": core_digest},
        {"path": base + ".js", "bytes": len(binding), "sha256": hashlib.sha256(binding).hexdigest()},
    ]
    records = {
        core_name: core,
        base + ".js": binding,
        "🧾️receipt.json": receipt,
        "🧾️sources.json": (json.dumps({"schema": "semio.plugin.component-sources/v1", "sourceTreeDigest": tree_digest, "rows": source_rows}, ensure_ascii=False, separators=(",", ":")) + "\n").encode(),
        "🧾️transpile.json": json.dumps(proof).encode(),
    }
    packed_core = core_name + ".gz.bin"
    for name, content in records.items():
        (issued / name).write_bytes(content)
        if name == core_name:
            (runtime / packed_core).write_bytes(gzip.compress(content, mtime=0))
        else:
            if name == base + ".js":
                content = content.replace(core_name.encode(), packed_core.encode())
            (runtime / name).write_bytes(content)

    stage = """
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';
import { build } from 'vite';
import { drawSourceWitnessPluginsV2 } from './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts';
import { prepareReleaseV1, releaseSiteV1 } from './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts';
const root = process.env.SEMIO_DRAW_LAUNCH_PROBE;
const workspace = join(root, 'w'), source = join(root, 'vite');
const verifyDrawPackVite = await import('./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧾️vite-source/🟦️.ts');
const verifyDrawPackNative = await import('./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧾️native-source/🟦️.ts');
const verify = async () => {
  const frontend = await verifyDrawPackVite.verifyDrawViteSourcesV2(workspace, source);
  await verifyDrawPackNative.verifyDrawNativeSourcesV1(workspace, source);
  return frontend;
};
const witness = drawSourceWitnessPluginsV2(workspace);
await build({
  root: workspace, configFile: false, publicDir: false, logLevel: 'silent',
  plugins: [witness.main], worker: { plugins: () => [witness.worker()] },
  build: { outDir: source, emptyOutDir: false, rollupOptions: { output: { entryFileNames: 'assets/entry.js', manualChunks: id => id.endsWith('/feature.ts') ? 'eager' : undefined } } },
});
const assets = (await readdir(join(source, 'assets'))).map(name => 'assets/' + name);
await mkdir(join(source, 'private'));
await writeFile(join(source, 'private/entry.js.map'), '{}');
await writeFile(join(source, 'private/entry.d.ts'), 'export declare const launcherProbe: boolean;');
await writeFile(join(source, '.semio-artifact.json'), JSON.stringify({
  version: 1, owner: 'os-dev:draw:react',
  files: ['index.html', ...assets, 'private/entry.js.map', 'private/entry.d.ts', '.semio-vite-sources.json'],
}));
const { drawStartRosterV1 } = await import('./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🚀️draw-start/🟦️.ts');
const roster = await drawStartRosterV1(source);
const frontend = await verify();
const options = { source, site: releaseSiteV1('draw'), kind: 'release', start: [...roster.start, ...frontend.startup.map(row => row.path)], coreContent: roster.coreContent };
const staged = await prepareReleaseV1({ ...options, output: join(root, 'pack') });
const fresh = await verify();
roster.verify(staged.release);
verifyDrawPackVite.verifyDrawViteStartupV2(staged.release, frontend, fresh);
const unmarked = { ...staged.release, files: staged.release.files.map(file => file.path === staged.release.entry ? { ...file, start: undefined } : file) };
assert.throws(() => verifyDrawPackVite.verifyDrawViteStartupV2(unmarked, frontend, fresh), /startup file differs/);
const altered = { ...staged.release, files: staged.release.files.map(row => row.path.endsWith('.core.wasm.gz.bin') ? { ...row, content: { ...row.content, sha256: '0'.repeat(64) } } : row) };
assert.throws(() => roster.verify(altered), /core differs/);
await staged.publishReceipt();
const corePath = join(source, roster.start.find(path => path.endsWith('.core.wasm.gz.bin')));
const coreOriginal = await readFile(corePath);
try {
  await writeFile(corePath, gzipSync(Buffer.from('changed core')));
  await assert.rejects(prepareReleaseV1({ ...options, output: join(root, 'core-stale') }), /Decoded core (exceeds|differs)/);
  await assert.rejects(readFile(join(root, 'core-stale', '.semio-site.json')), { code: 'ENOENT' });
} finally { await writeFile(corePath, coreOriginal); }
for (const path of ['feature.ts', 'fixture.css', 'palette.css', 'worker-dep.ts']) {
  const rejected = join(root, 'stale-' + path), changed = join(workspace, path);
  const original = await readFile(changed);
  let edited = false;
  try {
    await assert.rejects(async () => {
      const stale = await prepareReleaseV1({
        ...options, output: rejected,
        progress: () => { if (!edited) { edited = true; writeFileSync(changed, 'changed during staging'); } },
      });
      verifyDrawPackVite.verifyDrawViteStartupV2(stale.release, frontend, await verify());
      await stale.publishReceipt();
    }, error => error.message === 'Draw Vite witness file changed: ' + path);
    assert.ok(edited);
    await assert.rejects(readFile(join(rejected, '.semio-site.json')), { code: 'ENOENT' });
  } finally {
    await writeFile(changed, original);
  }
}
"""
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", stage],
                   env={**os.environ, "SEMIO_DRAW_LAUNCH_PROBE": directory}, check=True)
    report = inspect(
        output, issued / core_name, require_release=True, vite_dist=source, workspace=workspace,
        required_sources=(source_path,), required_vite_sources=frontend_paths,
    )
    assert report["kind"] == "release" and report["drawCore"]["sha256"] == core_digest
    expected_start = sorted("🔌️plugin-modules/🖍️draw/" + name for name in (base + ".js", packed_core))
    assert report["drawRuntimeStartup"]["files"] == expected_start
    assert report["drawRuntimeStartup"]["bytes"] == sum((output / name).stat().st_size for name in expected_start)
    assert report["bootstrap"] and report["vite"]["entry"] == "assets/entry.js" and report["vite"]["assets"] == 5
    witnessed = {row["path"] for row in json.loads((source / ".semio-vite-sources.json").read_text())["inputs"]}
    fixture_inputs = {"index.html", "entry.ts", "feature.ts", "worker.ts", "worker-dep.ts", "later.ts", "fixture.css", "palette.css"}
    expected_inputs = set(frontend_paths) | fixture_inputs
    assert witnessed == expected_inputs, {"missing": sorted(expected_inputs - witnessed), "unexpected": sorted(witnessed - expected_inputs)}
    assert report["viteSources"]["checked"] == len(expected_inputs)
    initial = report["viteSources"]["startup"]
    assert len(initial) == 3 and "assets/entry.js" in initial
    assert any(path.endswith(".css") for path in initial) and any(path.startswith("assets/eager-") for path in initial)
    assert "rel=\"modulepreload\"" not in (output / "index.html").read_text()
    assert report["viteSources"]["deferredStyles"] == [path for path in initial if path.endswith(".css")]
    recovery = output / "404.html"
    original_markup = recovery.read_bytes()
    try:
        assert b"data-semio-startup-style=" in original_markup
        recovery.write_bytes(original_markup.replace(b"data-semio-startup-style=", b"href="))
        try:
            inventory["verify_startup_styles"](output, source, initial)
        except ValueError as error:
            assert "did not defer" in str(error)
        else:
            raise AssertionError("an early startup stylesheet was accepted")
    finally:
        recovery.write_bytes(original_markup)
    assert report["install"]["icons"] == ["icon-192.png", "icon-512.png"]
    assert report["install"]["social"] == "https://draw.semio-tech.com/social.png"
    verify_install = inventory["verify_draw_install"]
    paths = {row["path"]: row for row in json.loads((output / "semio-release.json").read_text())["files"]}
    assert verify_install(output, paths) == report["install"]
    for name, old, changed, expected in (
        ("manifest.webmanifest", b'"./"', b'"/another/"', "start_url"),
        ("404.html", b'content="1200"', b'content="1"', "preview"),
        ("icon-192.png", bytes.fromhex("000000c0000000c0"), bytes.fromhex("00000001000000c0"), "dimensions"),
    ):
        file = output / name
        original = file.read_bytes()
        assert old in original, name
        try:
            file.write_bytes(original.replace(old, changed, 1))
            try:
                verify_install(output, paths)
            except ValueError as error:
                assert expected in str(error), error
            else:
                raise AssertionError(f"Invalid Draw installation asset accepted: {name}")
        finally:
            file.write_bytes(original)
    incomplete = {**paths, "icon-192.png": {**paths["icon-192.png"], "start": False}}
    try:
        verify_install(output, incomplete)
    except ValueError as error:
        assert "startup" in str(error)
    else:
        raise AssertionError("Unguarded install icon was accepted")
    assert not (output / ".semio-vite-sources.json").exists(), "Vite's authored source witness is private"
    manifest = json.loads((output / "semio-release.json").read_text())
    packed_row = next(row for row in manifest["files"] if row["path"].endswith("/" + packed_core))
    assert packed_row["content"] == {"bytes": len(core), "sha256": core_digest}
    for filename in (report["bootstrap"], "semio-offline.js"):
        subprocess.run(["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "--check", "-"],
                       input=(output / filename).read_bytes(), check=True)

    missing_entry = """
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { JSDOM } from "jsdom";

for (const [file, pathname] of [["index.html", "/"], ["404.html", "/drawing/unknown"]]) {
  const html = await readFile(join(process.argv[1], file), "utf8");
  const { window } = new JSDOM(html, {url: "https://draw.fixture.test" + pathname, runScripts: "dangerously"});
  try {
    const boot = window.document.querySelector('script[type="module"][data-semio-release-entry]');
    assert(boot, file);
    boot.dispatchEvent(new window.Event("error"));
    assert(window.document.querySelector("[data-semio-entry-failed] button"), file);
    assert.equal(window.location.pathname, pathname);
  } finally { window.close(); }
}
"""
    subprocess.run(["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "-e", missing_entry, str(output)], check=True)
    destination = root / "site"
    destination.mkdir()
    previous = {"index.html": b"<html>Previous preview</html>", "CNAME": b"draw.fixture.test", "README.md": b"Existing notes"}
    for name, content in previous.items():
        (destination / name).write_bytes(content)
    (destination / "icon-192.png").write_bytes((output / "icon-192.png").read_bytes())
    promote = """
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { promoteSiteV1 } from './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts';
const root = process.env.SEMIO_DRAW_LAUNCH_PROBE;
const candidate = join(root, 'pack'), destination = join(root, 'site');
const index = join(destination, 'index.html');
const previous = await readFile(index);
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const request = { candidate, destination, receiptSha256: hash(await readFile(join(candidate, '.semio-site.json'))) };
await assert.rejects(promoteSiteV1({ ...request, dryRun: true, adopt: [{ path: 'index.html', sha256: '0'.repeat(64) }] }), /Adoption digest changed/);
const icon = 'icon-192.png';
const exact = { ...request, adopt: [{ path: 'index.html', sha256: hash(previous) }, { path: icon, sha256: hash(await readFile(join(destination, icon))) }] };
const preflight = await promoteSiteV1({ ...exact, dryRun: true });
assert.ok(preflight.written.includes('index.html'));
assert.ok(preflight.unchanged.includes(icon));
assert.ok(!preflight.written.includes(icon));
assert.deepEqual(await readFile(index), previous);
await promoteSiteV1(exact);
"""
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", promote],
                   env={**os.environ, "SEMIO_DRAW_LAUNCH_PROBE": directory}, check=True)
    installed = inspect(destination, issued / core_name, require_release=True, installed=True, vite_dist=source)
    assert installed["version"] == report["version"]
    assert installed["bootstrap"] == report["bootstrap"]
    owned = json.loads((destination / ".semio-site.json").read_text())["files"]
    assert any(row["path"] == "icon-192.png" for row in owned), "matching files explicitly adopted must enter the installed receipt"
    for path in ("CNAME", "README.md"):
        assert (destination / path).read_bytes() == previous[path]
    subprocess.run(["repo", "tools", "exec", "--light", "node", "--",
                    str(Path(__file__).with_name("draw-packaged-offline-probe-dec29.mjs")), str(destination)], check=True)
    print("Staged fixture passed release verification, digest-pinned promotion, and installed-byte verification.")

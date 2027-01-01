import gzip
import hashlib
import json
import runpy
import tempfile
import subprocess
import struct
import zlib
from pathlib import Path

ticket = Path(__file__).resolve().parent
inspect = runpy.run_path(str(ticket / "verify-pages-inventory-dec28.py"))["inspect"]
identity_path = Path(__file__).resolve().parents[7] / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🧪️tests/release-identity.json"
identity = json.loads(identity_path.read_text())
for body, expected in zip(identity["workers"], identity["versions"], strict=True):
    worker_digest = hashlib.sha256(body.encode()).hexdigest()
    payload = json.dumps([identity["kind"], identity["files"], worker_digest], ensure_ascii=False, separators=(",", ":")).encode()
    assert hashlib.sha256(payload).hexdigest() == expected


def row(path, value):
    return {"path": path, "bytes": len(value), "sha256": hashlib.sha256(value).hexdigest()}


def png(width, height):
    def chunk(name, body):
        return struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))
    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return bytes.fromhex("89504e470d0a1a0a") + chunk(b"IHDR", header) + chunk(
        b"IDAT", zlib.compress(bytes((1 + width * 3) * height))
    ) + chunk(b"IEND", b"")


def expect_refusal(root, core, phrase, vite):
    try:
        inspect(root, core, require_release=True, vite_dist=vite)
    except ValueError as error:
        assert phrase in str(error), error
    else:
        raise AssertionError(f"Expected refusal mentioning {phrase}")


with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    fixture = Path(directory)
    root = fixture / "site"
    issued = fixture / "issued"
    issued.mkdir()
    vite = fixture / "vite"
    (vite / "assets").mkdir(parents=True)
    entry = "assets/entry-test.js"
    entry_body = b"export const release = true;"
    lazy, lazy_body = "assets/lazy-test.js", b"export const lazy = true;"
    vite_receipt = json.dumps({
        "version": 1, "owner": "os-dev:draw:react", "files": ["index.html", entry, lazy],
    }).encode()
    (vite / ".semio-artifact.json").write_bytes(vite_receipt)
    (vite / "index.html").write_text(f'<script type="module" src="/{entry}"></script>')
    (vite / entry).write_bytes(entry_body)
    (vite / lazy).write_bytes(lazy_body)
    target = Path("🔌️plugin-modules/🖍️draw")
    (root / target).mkdir(parents=True)
    base = "semio_hub_draw_component"
    core = issued / f"{base}.core.wasm"
    helper = issued / f"{base}.core2.wasm"
    core.write_bytes(b"\x00asm\x01\x00\x00\x00")
    helper.write_bytes(core.read_bytes() + b"\x00\x01\x00")
    binding_name = f"{base}.js"
    binding = f"""getCoreModule('{core.name}');getCoreModule("{helper.name}");""".encode()
    (issued / binding_name).write_bytes(binding)
    workspace = fixture / "workspace"
    source_path = "✏️s/🔌️plugins/🖍️draw/🏭️component/🦀️.rs"
    source_input = workspace / source_path
    source_input.parent.mkdir(parents=True)
    source_input.write_bytes(b"fn draw() {}")
    source_rows = [[source_path, hashlib.sha256(source_input.read_bytes()).hexdigest()]]
    source_digest = hashlib.sha256(json.dumps(source_rows, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    component_digest = hashlib.sha256(core.read_bytes()).hexdigest()
    component = json.dumps({
        "schema": "semio.plugin.component-receipt/v1", "pluginId": "draw", "profile": "release",
        "sourceTreeDigest": source_digest, "wasmSha256": component_digest,
    }).encode()
    transpile = {
        "version": 1, "profile": "release", "optimization": "omitted", "optimized": [],
        "rawComponentSha256": component_digest, "componentReceiptSha256": hashlib.sha256(component).hexdigest(),
        "transpile": {"key": {"tools": {"base": base}}, "files": [row(path.name, path.read_bytes()) for path in (core, helper)]},
    }
    issuer = {
        "🧾️receipt.json": component,
        "🧾️transpile.json": json.dumps(transpile).encode(),
        "🧾️sources.json": json.dumps({
            "schema": "semio.plugin.component-sources/v1", "sourceTreeDigest": source_digest, "rows": source_rows,
        }, ensure_ascii=False).encode(),
    }
    (vite / target).mkdir(parents=True)
    for name, value in issuer.items():
        (issued / name).write_bytes(value)
        (vite / target / name).write_bytes(value)
    boot_body = b'import("./" + (await (await fetch("./semio-release.json")).json()).entry);'
    boot_path = "semio-boot-" + hashlib.sha256(boot_body).hexdigest()[:16] + ".js"
    metadata = (
        '<link rel="manifest" href="/manifest.webmanifest">'
        '<meta property="og:image" content="https://draw.semio-tech.com/social.png">'
        '<meta property="og:image:width" content="1200"><meta property="og:image:height" content="630">'
    )
    page = f'<html><head>{metadata}</head><script type="module" src="/{boot_path}"></script></html>'.encode()
    fallback = page.replace(b"<head>", b'<head><base href="/"><meta name="robots" content="noindex">')
    manifest_install = json.dumps({
        "start_url": "./", "scope": "./", "display": "standalone",
        "icons": [{"src": f"icon-{size}.png", "sizes": f"{size}x{size}", "type": "image/png"} for size in (192, 512)],
    }).encode()
    starter = {
        entry: entry_body,
        "index.html": page,
        "404.html": fallback,
        "manifest.webmanifest": manifest_install,
        "icon-192.png": png(192, 192),
        "icon-512.png": png(512, 512),
        "social.png": png(1200, 630),
        boot_path: boot_body,
        "🧾️packed.json": b'{"schema":"semio.web.packed-files/v1","files":[]}',
    }
    helper_hash = hashlib.sha256(helper.read_bytes()).hexdigest()[:16]
    encoded = {core: f"{core.name}.gz.bin", helper: f"{helper.stem}-{helper_hash}.wasm.gz.bin"}
    assets = {(target / "🧾️receipt.json").as_posix(): component, lazy: lazy_body}
    for source, name in encoded.items():
        assets[(target / name).as_posix()] = gzip.compress(source.read_bytes(), mtime=0)
        binding = binding.replace(source.name.encode(), name.encode())
    binding_path = (target / binding_name).as_posix()
    assets[binding_path] = binding

    def write_site(content_assets, *, receipt=True, decoded_identity=True, worker_body=b"// worker A\n"):
        content = {**starter, **content_assets}
        files = []
        for name, value in content.items():
            file_row = row(name, value)
            if name in starter or name == binding_path or name.endswith(".wasm.gz.bin"):
                file_row["start"] = True
            if decoded_identity and name.endswith(".wasm.gz.bin"):
                unpacked = row(name, gzip.decompress(value))
                file_row["content"] = {field: unpacked[field] for field in ("bytes", "sha256")}
            files.append(file_row)
        version_payload = json.dumps(["release", files, hashlib.sha256(worker_body).hexdigest()], ensure_ascii=False, separators=(",", ":")).encode()
        manifest = json.dumps({
            "schema": "semio.release/v1",
            "kind": "release",
            "version": hashlib.sha256(version_payload).hexdigest(),
            "entry": entry,
            "files": files,
        }, ensure_ascii=False).encode()
        content = {
            **starter, **content_assets,
            ".nojekyll": b"",
            "semio-release.json": manifest,
            "semio-offline.js": b"const RELEASE = " + manifest + b";\n" + worker_body,
        }
        for name, value in content.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(value)
        if receipt:
            (root / ".semio-site.json").write_text(json.dumps({"version": 1, "files": [row(name, value) for name, value in content.items()]}))

    write_site(assets, receipt=False)
    expect_refusal(root, core, "managed site receipt", vite)
    write_site(assets)
    expect_refusal(root, None, "issued Draw core", vite)
    expect_refusal(root, core, "issued Draw Vite distribution", None)
    report = inspect(root, core, require_release=True, vite_dist=vite)
    assert report["kind"] == "release"
    assert report["files"] == len(starter) + len(assets)
    assert report["install"]["icons"] == ["icon-192.png", "icon-512.png"]
    assert report["bootstrap"] == boot_path
    assert report["drawCore"]["bytes"] == len(core.read_bytes())
    no_workspace = subprocess.run([
        "repo", "tools", "exec", "--light", "python", "--",
        str(ticket / "verify-pages-inventory-dec28.py"), str(root), "--release",
        "--draw-core", str(core), "--vite-dist", str(vite),
    ], capture_output=True, text=True)
    assert no_workspace.returncode == 2 and "A production release preflight requires its workspace" in no_workspace.stderr
    vite_component = vite / target / "🧾️receipt.json"
    vite_component.write_bytes(component + b" ")
    expect_refusal(root, core, "Issued Vite Draw receipt differs", vite)
    vite_component.write_bytes(component)

    def check_sources(required=(source_path,)):
        return inspect(root, core, require_release=True, vite_dist=vite, workspace=workspace, required_sources=required)

    assert check_sources()["nativeSources"]["checked"] == 1
    source_input.write_bytes(b"fn draw() { let changed = true; }")
    try:
        check_sources()
    except ValueError as error:
        assert "does not match the current workspace" in str(error) and source_path in str(error), error
    else:
        raise AssertionError("A stale native source was accepted")
    source_input.write_bytes(b"fn draw() {}")
    new_input = "✏️s/🔌️plugins/🖍️draw/🏭️component/new.rs"
    (workspace / new_input).write_bytes(b"pub fn new_input() {}")
    try:
        check_sources((source_path, new_input))
    except ValueError as error:
        assert "absent from the issued Draw source roster" in str(error) and new_input in str(error), error
    else:
        raise AssertionError("An unrecorded required source was accepted")
    source_receipt = issued / "🧾️sources.json"
    source_receipt.write_text(json.dumps({**json.loads(issuer[source_receipt.name]), "rows": [[source_path, "0" * 64]]}))
    expect_refusal(root, core, "source roster digest", vite)
    source_receipt.write_bytes(issuer[source_receipt.name])

    frontend_path = "framework/renderer/canvas.ts"
    frontend = workspace / frontend_path
    frontend.parent.mkdir(parents=True)
    frontend.write_bytes(b"export const pointer = 1;")
    vite_sources = vite / ".semio-vite-sources.json"
    witnessed_custody = {**json.loads(vite_receipt), "files": [*json.loads(vite_receipt)["files"], vite_sources.name]}

    def check_frontend(required=(frontend_path,)):
        return inspect(root, core, require_release=True, vite_dist=vite, workspace=workspace, required_vite_sources=required)

    def refuse_frontend(message, required=(frontend_path,)):
        try:
            check_frontend(required)
        except ValueError as error:
            assert message in str(error), error
        else:
            raise AssertionError(f"Expected refusal mentioning {message}")

    refuse_frontend("frontend source witness was not issued")
    witness = {
        "version": 2, "owner": "os-dev:draw:react",
        "inputs": [row(frontend_path, frontend.read_bytes())],
        "outputs": [row(entry, entry_body), row(lazy, lazy_body)], "startup": [entry],
    }
    (vite / ".semio-artifact.json").write_text(json.dumps(witnessed_custody))
    vite_sources.write_text(json.dumps(witness))
    assert check_frontend()["viteSources"]["checked"] == 1
    assert inspect(root, vite_dist=vite, workspace=workspace, required_vite_sources=(frontend_path,))["viteSources"]["checked"] == 1
    frontend.write_bytes(b"export const pointer = 2;")
    refuse_frontend("Vite input differs from the current workspace")
    frontend.write_bytes(b"export const pointer = 1;")
    refuse_frontend("Required source is absent from the Vite source witness", (frontend_path, "framework/new.ts"))
    vite_sources.write_text(json.dumps({**witness, "outputs": [row("index.html", (vite / "index.html").read_bytes())]}))
    refuse_frontend("Vite source witness does not cover the exact published asset set")
    changed_output = row(entry, b"export const forged = true;")
    vite_sources.write_text(json.dumps({**witness, "outputs": [changed_output]}))
    refuse_frontend("Vite source witness does not cover the exact published asset set")
    vite_sources.write_text(json.dumps({**witness, "outputs": [changed_output, witness["outputs"][1]]}))
    refuse_frontend("Vite startup file differs from its witness")
    changed_lazy = row(lazy, b"export const lazy = false;")
    vite_sources.write_text(json.dumps({**witness, "outputs": [witness["outputs"][0], changed_lazy]}))
    refuse_frontend("Vite witness output differs from the issued distribution")
    vite_sources.unlink()
    (vite / ".semio-artifact.json").write_bytes(vite_receipt)

    version_a = report["version"]
    write_site(assets, worker_body=b"// worker B\n")
    assert inspect(root, core, require_release=True, vite_dist=vite)["version"] != version_a
    worker = root / "semio-offline.js"
    worker.write_bytes(worker.read_bytes() + b"tampered")
    expect_refusal(root, core, "worker identity", vite)
    write_site(assets)
    worker.write_bytes(worker.read_bytes().replace(b"const RELEASE = ", b"const RELEASE =  ", 1))
    expect_refusal(root, core, "worker manifest", vite)

    write_site(assets, decoded_identity=False)
    expect_refusal(root, core, "decoded core identity", vite)

    for launch_page in ("index.html", "404.html"):
        write_site({**assets, launch_page: starter[launch_page].replace(boot_path.encode(), entry.encode())})
        expect_refusal(root, core, f"{launch_page} bootstrap", vite)
    write_site({**assets, "index.html": page.replace(b"</html>", b'<script type="module"></script></html>')})
    expect_refusal(root, core, "index.html bootstrap", vite)
    write_site({**assets, "404.html": page})
    expect_refusal(root, core, "404 recovery page needs the root base and noindex", vite)
    write_site({**assets, "social.png": png(1199, 630)})
    expect_refusal(root, core, "Draw preview image has incorrect dimensions", vite)
    write_site({**assets, boot_path: boot_body + b" "})
    expect_refusal(root, core, "bootstrap filename", vite)

    write_site({**assets, binding_path: binding.replace(encoded[core].encode(), b"foreign.wasm.gz.bin")})
    expect_refusal(root, core, "Draw binding", vite)
    write_site({**assets, (target / encoded[helper]).as_posix(): gzip.compress(core.read_bytes(), mtime=0)})
    expect_refusal(root, core, "issued Draw core", vite)
    write_site({**assets, (target / "🧾️receipt.json").as_posix(): b"{}"})
    expect_refusal(root, core, "issued Draw receipt", vite)

    write_site(assets)
    (issued / "🧾️sources.json").write_text(json.dumps({
        "schema": "semio.plugin.component-sources/v1", "sourceTreeDigest": component_digest,
    }))
    expect_refusal(root, core, "issued Draw receipts", vite)
    (issued / "🧾️sources.json").write_bytes(issuer["🧾️sources.json"])

    (issued / "🧾️transpile.json").write_text(json.dumps({
        "version": 1, "profile": "release", "rawComponentSha256": source_digest,
        "componentReceiptSha256": hashlib.sha256(component).hexdigest(),
    }))
    expect_refusal(root, core, "issued Draw receipts", vite)
    (issued / "🧾️transpile.json").write_bytes(issuer["🧾️transpile.json"])

    wrong_core = {**transpile, "transpile": {**transpile["transpile"], "files": [
        row(core.name, helper.read_bytes()), row(helper.name, helper.read_bytes()),
    ]}}
    (issued / "🧾️transpile.json").write_text(json.dumps(wrong_core))
    expect_refusal(root, core, "selected Draw core differs", vite)

    optimized = {**wrong_core, "optimization": "applied", "optimized": [
        {
            "core": path.name,
            "observation": {
                "key": {
                    "inputs": {"core": wrong_core["transpile"]["files"][i]["sha256"]},
                    "tools": {"wasm-opt": "fixture binaryen", "binary": component_digest, "args": "-Oz"},
                },
                "files": [row("core.wasm", path.read_bytes())],
            },
        }
        for i, path in enumerate((core, helper))
    ]}
    (issued / "🧾️transpile.json").write_text(json.dumps(optimized))
    (vite / target / "🧾️transpile.json").write_text(json.dumps(optimized))
    assert inspect(root, core, require_release=True, vite_dist=vite)["drawCore"] == report["drawCore"]
    (vite / target / "🧾️transpile.json").write_bytes(issuer["🧾️transpile.json"])
    (issued / "🧾️transpile.json").write_text(json.dumps({**optimized, "optimized": optimized["optimized"][1:]}))
    expect_refusal(root, core, "optimized core coverage", vite)
    optimized["optimized"][0]["observation"]["key"]["inputs"]["core"] = source_digest
    (issued / "🧾️transpile.json").write_text(json.dumps(optimized))
    expect_refusal(root, core, "optimization input", vite)
    (issued / "🧾️transpile.json").write_bytes(issuer["🧾️transpile.json"])

    write_site({**assets, (target / "🧾️sources.json").as_posix(): issuer["🧾️sources.json"]})
    expect_refusal(root, core, "development custody", vite)
    write_site({**assets, ".semio-artifact.json": vite_receipt})
    expect_refusal(root, core, "development custody", vite)
    write_site({**assets, entry: b"export const release = false;"})
    expect_refusal(root, core, "issued Vite asset", vite)
    write_site(assets)
    (vite / ".semio-artifact.json").write_text("{}")
    expect_refusal(root, core, "Vite custody receipt", vite)
    (vite / ".semio-artifact.json").write_bytes(vite_receipt)
    write_site({**assets, "assets/old.js": b"export {};"})
    expect_refusal(root, core, "Vite asset set", vite)
    (vite / "index.html").write_text('<script type="module" src="/assets/old.js"></script>')
    write_site(assets)
    expect_refusal(root, core, "issued Vite entry", vite)
    (vite / "index.html").write_text(f'<script type="module" src="/{entry}"></script>')
    (root / ".semio-site.json").write_text(json.dumps({"version": 1, "files": [row("index.html", starter["index.html"])]}))
    assert inspect(root, core, require_release=True, installed=True, vite_dist=vite)["drawCore"] == report["drawCore"]
    try:
        inspect(root, core, require_release=True, vite_dist=vite)
    except AssertionError:
        pass
    else:
        raise AssertionError("Candidate mode requires custody of all files")
    print("Release admission verifies the issued Draw runtime, Vite assets, and installed custody. It rejects altered bindings, cores, frontend assets, boot pages, entry, and receipts.")

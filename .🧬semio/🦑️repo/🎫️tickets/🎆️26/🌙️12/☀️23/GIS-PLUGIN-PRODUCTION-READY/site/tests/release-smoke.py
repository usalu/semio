"""📡️ Smoke-test the Pages checkout over HTTP with a standard static server."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from gzip import BadGzipFile, GzipFile
from html.parser import HTMLParser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import threading
from urllib.parse import quote, urljoin, urlsplit
from urllib.request import Request, urlopen
from zlib import error as DeflateError


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


class PageAssets(HTMLParser):
    def __init__(self):
        super().__init__()
        self.assets = set()

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        key = {"img": "src", "link": "href", "script": "src"}.get(tag)
        if key and (url := attrs.get(key)) and not urlsplit(url).scheme and not url.startswith("//"):
            self.assets.add(url)


def verify_wasm_core(response, path):
    try:
        with GzipFile(fileobj=response) as core:
            assert core.read(8) == b"\x00asm\x01\x00\x00\x00", f"{path} lacks the WebAssembly core header"
            while core.read(1024 * 1024):
                pass
    except (BadGzipFile, EOFError, DeflateError) as error:
        raise AssertionError(f"{path} contains an invalid gzip stream") from error


def check_site(root, require_stdio=False, expected_channel=None):
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=root)) as server:
        listener = threading.Thread(target=server.serve_forever)
        listener.start()
        origin = f"http://127.0.0.1:{server.server_port}"

        def request(path, method="GET"):
            return urlopen(Request(origin + quote(path, safe="/%"), method=method), timeout=10)

        try:
            assets = {"/preview/map.jpg", "/preview/terrain.jpg"}
            for route, title in (("/", "GIS"), ("/map/", "Map"), ("/terrain/", "Terrain")):
                with request(route) as response:
                    html = response.read().decode("utf-8")
                    assert response.status == 200 and f"<title>semio · {title}</title>" in html
                parser = PageAssets()
                parser.feed(html)
                assets.update(urljoin(route, asset) for asset in parser.assets)
            with request("/offline.js") as response:
                worker = response.read().decode("utf-8")
            manifest = re.search(r"^const FILES = new Set\((\[.*\])\);$", worker, re.M)
            offline_files = set(json.loads(manifest[1]))
            assert {"/", "/map/", "/terrain/"}.issubset(offline_files)
            modules = {"gis": "/🔌️plugin-modules/🌍️gis"}
            if require_stdio:
                modules["stdio"] = "/🔌️plugin-modules/🗄️stdio"
            channels, manifests, cores = set(), {}, set()
            for plugin, directory in modules.items():
                descriptor_path = directory + "/🔣️.json"
                with request(descriptor_path) as response:
                    descriptor = json.load(response)
                manifest = descriptor["manifest"]
                assert manifest["pluginId"] == plugin, descriptor_path
                manifests[plugin] = manifest
                channels.add(descriptor["executionProtocol"]["appChannelVersion"])
                engines = {name for name in offline_files if name.startswith(directory + "/") and name.endswith(".wasm.gz.bin")}
                assert engines, f"Missing compressed Wasm for {plugin}"
                cores.update(engines)
                assets.update(engines | {descriptor_path, directory + "/🛂️.descriptor.semio", directory + "/🌉️bridge.js"})
            assert len(channels) == 1, f"Components use different browser channels: {sorted(channels)}"
            channel = channels.pop()
            if expected_channel is not None:
                assert channel == expected_channel, f"Expected browser channel {expected_channel}, got {channel}"
            if require_stdio:
                stdio = [(row["version"], row.get("activation")) for row in manifests["gis"]["dependencies"] if row["pluginId"] == "stdio"]
                assert stdio == [("=" + manifests["stdio"]["version"], "on-demand")], f"Stdio does not match the on-demand GIS dependency: {stdio}"
            assert assets.issubset(offline_files), sorted(assets - offline_files)

            def verify_asset(path):
                with request(path, "HEAD") as reply:
                    assert reply.status == 200 and int(reply.headers["Content-Length"]) > 0, path
                if path in cores:
                    with request(path) as reply:
                        verify_wasm_core(reply, path)

            with ThreadPoolExecutor(max_workers=4) as pool:
                list(pool.map(verify_asset, sorted(assets)))
            print(f"Verified three routes, {len(assets)} assets, {len(cores)} gzip Wasm cores and browser channel {channel} for {", ".join(modules)} over HTTP")
        finally:
            server.shutdown()
            listener.join()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--require-stdio", action="store_true")
    parser.add_argument("--channel", type=int)
    args = parser.parse_args()
    check_site(args.directory.resolve(), args.require_stdio, args.channel)

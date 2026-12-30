"""🌐 Serve the installed Block Pages proof locally."""

import argparse
from functools import partial
from hashlib import sha256
import json
from pathlib import Path, PurePosixPath
import runpy
from threading import Event
from urllib.parse import unquote, urlsplit
from urllib.request import urlopen


def main():
    """🧪 Verify the route HTML and expose only files from the installed receipt."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("site", type=Path)
    site = parser.parse_args().site.resolve(strict=True)
    receipt_file = site / ".semio-site.json"
    initial = receipt_file.read_bytes()
    receipt = json.loads(initial)
    files = {row["path"]: row for row in receipt["files"]}
    helpers = runpy.run_path(str(Path(__file__).with_name("🐍️verify-pages-candidate.py")))
    page_requests = helpers["PageRequests"]

    class ProofRequests(page_requests):
        def send_head(self):
            if receipt_file.read_bytes() != initial:
                self.send_error(503, "The installed Block receipt changed")
                return None
            name = unquote(urlsplit(self.path).path).lstrip("/")
            if not name or name.endswith("/"):
                name += "index.html"
            relative = PurePosixPath(name)
            if name not in files or ".." in relative.parts or relative.as_posix() != name:
                self.send_error(404)
                return None
            return super().send_head()

    with helpers["serve_pages"](partial(ProofRequests, directory=str(site))) as address:
        for route in ("block2d", "block3d", "block5d"):
            with urlopen(f"{address}/{route}/", timeout=10) as response:
                body = response.read()
            entry = files[f"{route}/index.html"]
            if (len(body), sha256(body).hexdigest()) != (entry["bytes"], entry["sha256"]):
                raise ValueError(f"{route} served HTML from a different build")
        print(json.dumps({"preview": address, "pagesReceipt": sha256(initial).hexdigest()}), flush=True)
        Event().wait()


if __name__ == "__main__":
    main()

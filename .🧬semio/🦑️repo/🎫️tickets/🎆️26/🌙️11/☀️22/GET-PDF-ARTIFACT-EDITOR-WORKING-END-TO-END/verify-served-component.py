"""🌐️ Checks every served PDF component file against the verified staging receipt."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from urllib.parse import quote, urljoin, urlparse
from urllib.request import urlopen

host, receipt = sys.argv[1:]
assert urlparse(host).hostname in {"localhost", "127.0.0.1", "::1"}
expected = json.loads(Path(receipt).read_text())["files"]
assert any(name.endswith(".wasm") for name in expected)
for module in expected:
    route = quote("🔌️plugin-modules/📘️stdio-pdf/" + module)
    digest = sha256()
    with urlopen(urljoin(host, route), timeout=90) as response:
        assert response.status == 200, module
        if module.endswith(".wasm"):
            assert response.headers.get_content_type() == "application/wasm", module
        while block := response.read(1 << 20):
            digest.update(block)
    assert digest.hexdigest() == expected[module], module
    print(module, digest.hexdigest(), flush=True)

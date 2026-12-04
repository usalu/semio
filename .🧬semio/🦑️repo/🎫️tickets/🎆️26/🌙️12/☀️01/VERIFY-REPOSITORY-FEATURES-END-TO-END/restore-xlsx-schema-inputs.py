"""📗 Restore upstream XLSX XML schema archives into the ticket test workspace."""

from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.request import Request, urlopen


root = Path(__file__).resolve().parent / "🗑️generated/xsd"
sources = json.loads(Path(__file__).with_name("xlsx-schema-inputs.json").read_bytes())


def fetch(entry):
    """🔽 Verify the pinned content before reusing or publishing it."""
    filename = entry["path"]
    destination = root / filename
    if destination.is_file() and hashlib.sha256(destination.read_bytes()).hexdigest() == entry["sha256"]:
        return filename
    destination.parent.mkdir(parents=True, exist_ok=True)
    request = Request(entry["url"], headers={"User-Agent": "Mozilla/5.0"})
    with urlopen(request, timeout=30) as response:
        payload = response.read(64 * 1024 * 1024 + 1)
    if len(payload) > 64 * 1024 * 1024:
        raise ValueError(f"Oversized schema download: {filename}")
    if hashlib.sha256(payload).hexdigest() != entry["sha256"]:
        raise ValueError(f"Schema digest mismatch: {filename}")
    with NamedTemporaryFile(dir=destination.parent, delete=False) as handle:
        temporary = Path(handle.name)
        try:
            handle.write(payload)
            handle.close()
            temporary.replace(destination)
        finally:
            temporary.unlink(missing_ok=True)
    return filename


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as pool:
        for name in pool.map(fetch, sources):
            print(name)

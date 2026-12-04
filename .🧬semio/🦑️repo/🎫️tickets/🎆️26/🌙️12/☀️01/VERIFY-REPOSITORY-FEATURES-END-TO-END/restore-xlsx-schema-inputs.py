"""📗 Restore upstream XLSX XML schema archives into the ticket test workspace."""

from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.request import urlopen


root = Path(__file__).resolve().parent / "🗑️generated/xsd"
ecma = "https://ecma-international.org/wp-content/uploads/"
dublin = "https://www.dublincore.org/schemas/xmls/qdc/2003/04/02/"
sources = {
    "ECMA-376-1_5th_edition_december_2016.zip": ecma + "ECMA-376-1_5th_edition_december_2016.zip",
    "ECMA-376-2_5th_edition_december_2021.zip": ecma + "ECMA-376-2_5th_edition_december_2021.zip",
    "part4.zip": ecma + "ECMA-376-4_5th_edition_december_2016.zip",
    **{f"metadata/{file}": dublin + file for file in ("dc.xsd", "dcterms.xsd", "dcmitype.xsd")},
    "metadata/xml-2001-03.xsd": "https://www.w3.org/2001/03/xml.xsd",
}


def fetch(entry):
    """🔽 Publish one complete download for the schema validator to hash."""
    filename, url = entry
    destination = root / filename
    if destination.exists():
        return filename
    destination.parent.mkdir(parents=True, exist_ok=True)
    with urlopen(url, timeout=30) as response:
        payload = response.read(64 * 1024 * 1024 + 1)
    if len(payload) > 64 * 1024 * 1024:
        raise ValueError(f"Oversized schema download: {filename}")
    with NamedTemporaryFile(dir=destination.parent, delete=False) as handle:
        temporary = Path(handle.name)
        try:
            handle.write(payload)
            handle.close()
            temporary.replace(destination)
        finally:
            temporary.unlink(missing_ok=True)
    return filename


with ThreadPoolExecutor(max_workers=4) as pool:
    for name in pool.map(fetch, sources.items()):
        print(name)

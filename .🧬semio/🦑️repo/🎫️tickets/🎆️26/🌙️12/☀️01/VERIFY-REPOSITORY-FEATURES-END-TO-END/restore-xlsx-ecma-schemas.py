"""🧾 Restore exact ECMA workbook validation inputs from their normative publishers."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.request import Request, urlopen

ticket = Path(__file__).resolve().parent
output = ticket / "🗑️generated" / "xsd"
publisher = "https://ecma-international.org/wp-content/uploads"
dublin = "https://www.dublincore.org/schemas/xmls/qdc/2003/04/02"
artifacts = (
    ("ECMA-376-1_5th_edition_december_2016.zip", f"{publisher}/ECMA-376-1_5th_edition_december_2016.zip", "9d0bcad9cf06054785b03762fcfadbf6bab7e54a5f9d69434e34b7fd464d4129"),
    ("ECMA-376-2_5th_edition_december_2021.zip", f"{publisher}/ECMA-376-2_5th_edition_december_2021.zip", "1d489dc491168ea1f9e9a59063acc8dd5f02b4ad1d21aa7ec19ba9a58d020c70"),
    ("part4.zip", f"{publisher}/ECMA-376-4_5th_edition_december_2016.zip", "bd25da1109f73762356596918bf5ff8b74a1331642dba5f1c1d1dfc6bed34ecd"),
    ("metadata/dc.xsd", f"{dublin}/dc.xsd", "bc1d454db1bb20dfb1867a3fe0cf007775fc4afa33a5df425c12d854f049f1f6"),
    ("metadata/dcterms.xsd", f"{dublin}/dcterms.xsd", "6328c8b574c166f8ebc28d07231e6ee47121e9791689b70c3afa665f22099fed"),
    ("metadata/dcmitype.xsd", f"{dublin}/dcmitype.xsd", "4980845d0bedcf45e707fa64eb47492ae4f95ac4ae42f5c3c68b58c0bc9e8e49"),
    ("metadata/xml-2001-03.xsd", "https://www.w3.org/2001/03/xml.xsd", "0ed94db44402526e7a683424d0bd4b65e5bc50e65d9b9a762b11b30bae06d0c8"),
)


def restore(artifact):
    """🔏 Publish one input only after its full expected digest matches."""
    name, url, expected = artifact
    path = output / name
    if path.is_file() and sha256(path.read_bytes()).hexdigest() == expected:
        return name
    request = Request(url, headers={"User-Agent": "Semio XLSX schema verification"})
    with urlopen(request, timeout=30) as response:
        payload = response.read(64 * 1024 * 1024 + 1)
    if len(payload) > 64 * 1024 * 1024 or sha256(payload).hexdigest() != expected:
        raise ValueError(f"{name} did not match its expected SHA-256")
    path.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="schema-download-", dir=path.parent) as directory:
        temporary = Path(directory) / "download"
        temporary.write_bytes(payload)
        temporary.replace(path)
    return name


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as pool:
        for name in pool.map(restore, artifacts):
            print(f"Verified {name}", flush=True)

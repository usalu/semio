"""🧾 Independently check the sealed inventory installed in a Pages checkout."""

import argparse
import hashlib
import json
from pathlib import Path
import stat
from unicodedata import normalize
from urllib.parse import quote, urlsplit
from urllib.request import HTTPRedirectHandler, ProxyHandler, build_opener


MANIFEST = "site-release.json"
CHUNK_SIZE = 1024 * 1024
MAX_GIT_BLOB_BYTES = 100 * CHUNK_SIZE
MAX_SITE_BYTES = 1_000_000_000


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        """🧭 Reject redirects when hashing the requested preview."""
        return None


def file_digest(source):
    """🔎 Hash a binary stream and count its bytes."""
    digest = hashlib.sha256()
    size = 0
    while chunk := source.read(CHUNK_SIZE):
        digest.update(chunk)
        size += len(chunk)
    return digest.hexdigest(), size


def files(path):
    """📂 Walk managed paths while refusing links and nonregular objects."""
    mode = path.lstat().st_mode
    if stat.S_ISREG(mode):
        yield path
    elif stat.S_ISDIR(mode):
        for child in path.iterdir():
            yield from files(child)
    else:
        raise ValueError(f"nonregular managed path {path}")


def portable_path_length(root, managed):
    """🪟 Check portable spellings and measure paths in UTF-16 code units."""
    spellings = {}
    longest = 0
    for path in managed:
        original = ()
        canonical = ()
        for part in path.relative_to(root).parts:
            device = part.partition(".")[0].rstrip(" ").upper()
            if (
                part.endswith((" ", "."))
                or any(ord(char) < 32 or char in '<>:"/\\|?*' for char in part)
                or device in ("CON", "PRN", "AUX", "NUL")
                or (len(device) == 4 and device[:3] in ("COM", "LPT") and device[3] in "123456789¹²³")
            ):
                raise ValueError(f"nonportable managed path {path.relative_to(root)}")
            original += (part,)
            canonical += (normalize("NFC", part.casefold()),)
            if spellings.setdefault(canonical, original) != original:
                raise ValueError(f"managed path collides after case folding or normalization: {path.relative_to(root)}")
        longest = max(longest, len(str(path).encode("utf-16-le")) // 2)
    return longest


def verify(root, profile, artifact, url):
    """🧮 Match installed bytes and optionally every served response to the expected identity."""
    manifest = root / MANIFEST
    if not stat.S_ISREG(manifest.lstat().st_mode):
        raise ValueError("the checkout manifest is not a regular file")
    identity = json.loads(manifest.read_bytes())
    if not isinstance(identity, dict) or identity.get("profile") != profile or identity.get("artifact") != artifact:
        raise ValueError("the checkout identity differs from the expected profile or artifact")
    entries = identity.get("entries")
    if not isinstance(entries, list) or not entries or any(
        not isinstance(entry, str) or not entry or entry in (".", "..", ".git", MANIFEST)
        or "/" in entry or chr(92) in entry or ":" in entry for entry in entries
    ) or len(entries) != len(set(entries)):
        raise ValueError("invalid checkout inventory roots")
    if url:
        origin = urlsplit(url)
        if origin.scheme != "http" or origin.netloc not in (
            f"127.0.0.1:{origin.port}", f"[::1]:{origin.port}",
        ) or not origin.port or origin.path not in ("", "/") or origin.query or origin.fragment:
            raise ValueError("verification URL must be a loopback HTTP origin with an explicit port")
        url = url.rstrip("/")
    opener = build_opener(ProxyHandler({}), NoRedirect)
    inventory = []
    total_bytes = 0
    largest_file = 0
    managed = [manifest]
    for entry in entries:
        managed.extend(files(root / entry))
    longest_path = portable_path_length(root, managed)
    if longest_path > 256:
        raise ValueError(f"managed path length {longest_path} exceeds 256 UTF-16 code units")
    for path in managed:
        relative = path.relative_to(root).as_posix()
        with path.open("rb") as source:
            digest, size = file_digest(source)
        if size > MAX_GIT_BLOB_BYTES:
            raise ValueError(f"managed file exceeds 100 MiB: {relative}")
        if url:
            with opener.open(f"{url}/{quote(relative)}", timeout=10) as response:
                if response.status != 200 or file_digest(response) != (digest, size):
                    raise ValueError(f"served bytes differ for {relative}")
        if path != manifest:
            inventory.append([relative, digest])
        total_bytes += size
        largest_file = max(largest_file, size)
    if total_bytes > MAX_SITE_BYTES:
        raise ValueError("managed site exceeds 1 GB")
    if not inventory:
        raise ValueError("empty checkout inventory")
    inventory.sort(key=lambda entry: entry[0].encode("utf-16-be"))
    encoded = json.dumps(inventory, ensure_ascii=False, separators=(",", ":")).encode()
    if hashlib.sha256(encoded).hexdigest() != artifact:
        raise ValueError("installed inventory differs from the expected artifact")
    return {
        "profile": profile, "artifact": artifact, "files": len(managed),
        "bytes": total_bytes, "largestFileBytes": largest_file,
        "longestPath": longest_path, "verifiedHttp": bool(url),
    }


def main():
    """🖥 Parse the checkout, expected identity and optional preview origin."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("profile", choices=("prototype", "release"))
    parser.add_argument("artifact")
    parser.add_argument("--url")
    args = parser.parse_args()
    try:
        result = verify(args.checkout.absolute(), args.profile, args.artifact, args.url)
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")
    print(json.dumps(result))


if __name__ == "__main__":
    main()

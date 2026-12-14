from hashlib import file_digest
import json
from pathlib import Path
import sys
import tarfile


def sha256_file(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def archive_snapshot(root, expected_digest, output):
    header = json.loads((root / ".snapshot.json").read_text(encoding="utf-8"))
    if header["digest"] != expected_digest:
        raise ValueError(f"Unexpected snapshot digest for {root}")

    with output.open("xb") as stream:
        with tarfile.open(fileobj=stream, mode="w:gz", compresslevel=1) as archive:
            archive.add(root, arcname=".")

    files = 0
    links = 0
    with tarfile.open(output, mode="r:gz") as archive:
        for member in archive:
            source = root / member.name
            if member.issym():
                if not source.is_symlink() or source.readlink().as_posix() != member.linkname:
                    raise ValueError(f"Archive symbolic link changed: {member.name}")
                links += 1
            elif member.isfile() or member.islnk():
                with archive.extractfile(member) as stream:
                    digest = file_digest(stream, "sha256").hexdigest()
                if digest != sha256_file(source):
                    raise ValueError(f"Archive file changed: {member.name}")
                files += 1
            elif not member.isdir():
                raise ValueError(f"Unexpected archive entry: {member.name}")

    if files != header["files"] + 2 or links != header["links"]:
        raise ValueError(f"Archive entry count changed: {files} files and {links} links")
    return {
        "file": output.name,
        "checkoutDigest": expected_digest,
        "sha256": sha256_file(output),
        "bytes": output.stat().st_size,
        "files": files - 2,
        "links": links,
    }


output_directory = Path(sys.argv[1])
arguments = iter(sys.argv[2:])
for root, digest, name in zip(arguments, arguments, arguments, strict=True):
    print(json.dumps(archive_snapshot(Path(root), digest, output_directory / name)), flush=True)

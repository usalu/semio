import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re


def verify_plan(output, destination, prior, candidate=None):
    """🔐️ Check a flat Pages publication plan against its inspected prior ownership."""
    required = {".nojekyll", "index.html", "404.html"}
    protected = {".git", "cname", "readme.md", ".semio-site.json"}
    operations = {"write": set(), "remove": set(), "keep": set()}
    seen = set()
    summaries = []
    summary = re.compile(
        r"Would (?:publish|promote) (\d+) files, (\d+) bytes, to "
        + re.escape(str(destination))
        + r": (\d+) written, (\d+) removed, (\d+) unchanged"
    )
    for line in output.splitlines():
        if line.startswith(("Would publish ", "Would promote ")):
            summaries.append(summary.fullmatch(line))
        action, _, name = line.partition(" ")
        if action not in operations:
            continue
        path = PurePosixPath(name)
        if (
            not path.parts
            or path.is_absolute()
            or path.as_posix() != name
            or ".." in path.parts
            or path.parts[0].lower() in protected
            or any(character in name for character in ("\\", ":"))
            or name in seen
        ):
            raise ValueError(f"Unexpected {action} path {name!r}")

        file = destination.joinpath(*path.parts)
        present = file.exists() or file.is_symlink()
        if (
            (action == "remove" and (name not in prior or not present))
            or (action == "keep" and not present)
            or (action == "write" and present and name not in prior)
        ):
            raise ValueError(f"Unexpected {action} disposition for {name!r}")

        seen.add(name)
        operations[action].add(name)

    if len(summaries) != 1 or summaries[0] is None:
        raise ValueError("Missing or mismatched flat Pages plan summary")
    files, size, writes, removes, keeps = map(int, summaries[0].groups())
    counts = {action: len(paths) for action, paths in operations.items()}
    if (
        counts != {"write": writes, "remove": removes, "keep": keeps}
        or files != writes + keeps
        or size <= 0
        or not required <= operations["write"] | operations["keep"]
        or not prior <= seen
    ):
        raise ValueError(f"Incomplete Pages plan: {counts}")
    if candidate is not None and candidate != (operations["write"] | operations["keep"], size):
        raise ValueError("Pages plan differs from the accepted package")
    return {**counts, "bytes": size}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Review a canonical flat Pages publisher dry run")
    parser.add_argument("site", type=Path)
    parser.add_argument("prior_receipt", type=Path)
    parser.add_argument("prior_sha256")
    parser.add_argument("dry_run_log", type=Path)
    parser.add_argument("--candidate-receipt", type=Path)
    options = parser.parse_args()
    prior_bytes = options.prior_receipt.read_bytes()
    if hashlib.sha256(prior_bytes).hexdigest() != options.prior_sha256:
        raise ValueError("Prior Pages receipt differs from the reviewed digest")
    prior = json.loads(prior_bytes)
    prior_paths = {file["path"] for file in prior["files"]}
    if prior["version"] != 1 or "assetReleases" in prior or len(prior_paths) != len(prior["files"]):
        raise ValueError("Unexpected prior flat Pages receipt")
    candidate = None
    if options.candidate_receipt:
        staged = json.loads(options.candidate_receipt.read_text(encoding="utf-8"))
        paths = {file["path"] for file in staged["files"]}
        if staged["version"] != 1 or "assetReleases" in staged or len(paths) != len(staged["files"]):
            raise ValueError("Unexpected candidate flat Pages receipt")
        candidate = paths, sum(file["bytes"] for file in staged["files"])
    report = verify_plan(options.dry_run_log.read_text(encoding="utf-8"), options.site.resolve(strict=True), prior_paths, candidate)
    print(json.dumps(report, sort_keys=True))

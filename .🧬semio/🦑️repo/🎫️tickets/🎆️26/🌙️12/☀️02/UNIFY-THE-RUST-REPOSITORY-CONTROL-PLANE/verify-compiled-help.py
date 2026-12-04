"""📖️ Compare every public build help page and time paired process launches."""
import argparse
import difflib
import hashlib
import json
from math import ceil
import os
from pathlib import Path
import statistics
import subprocess
import time


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("routes", type=Path)
    parser.add_argument("--catalogue", type=Path)
    parser.add_argument("--previous-catalogue", type=Path)
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--runs", type=int, default=25)
    args = parser.parse_args()
    root = args.root.resolve()
    assert 5 <= args.runs <= 100
    catalogue = args.catalogue or next(root.glob("*/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json"))
    snapshots = json.loads(catalogue.read_text(encoding="utf-8"))["snapshots"]
    previous_snapshots = (json.loads(args.previous_catalogue.read_text(encoding="utf-8"))["snapshots"]
                          if args.previous_catalogue else snapshots)
    routes = json.loads(args.routes.read_text(encoding="utf-8"))["operations"]
    required = {"root", *(item["operation"] for item in routes), *(
        f"{item['operation']} {sub['name']}" for item in routes for sub in item["subcommands"]
    )}
    assert set(snapshots) == {"en", "de"}
    assert all(required <= pages.keys() for pages in snapshots.values())
    assert snapshots["en"].keys() == snapshots["de"].keys()
    binaries = {"previous": args.previous.resolve(), "candidate": args.candidate.resolve()}
    identities = {name: digest(file) for name, file in binaries.items()}
    assert len(set(identities.values())) == 2
    base = dict(os.environ, LC_ALL="C.UTF-8", LANG="C.UTF-8")
    for key in ("SEMIO_LANGUAGE", "LANGUAGE", "LC_MESSAGES", "SEMIO_REPO_PROFILE", "SEMIO_BUILD_TOOL", "SEMIO_BUILD_WORKERS"):
        base.pop(key, None)

    def invoke(binary, arguments, overrides=None, profile=None):
        environment = dict(base, **(overrides or {}))
        if profile:
            environment["SEMIO_REPO_PROFILE"] = profile
        return subprocess.run([binary, "--repo", root, *arguments], cwd=Path.cwd(), env=environment,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=12, check=False)

    def compare_rows(old, new):
        return (old.returncode, old.stdout, old.stderr) == (new.returncode, new.stdout, new.stderr)

    def describe(data):
        return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}

    def summarize_difference(left, right):
        diff = difflib.unified_diff(left.decode("utf-8", "replace").splitlines(), right.decode("utf-8", "replace").splitlines(), n=1)
        return [line[:240] for _, line in zip(range(15), diff)]

    def fixture_bytes(source, language, page):
        return ("\n".join(source[language][page]) + "\n").encode("utf-8")

    def fixture_matches(outcome, expected, page):
        text = outcome.stdout
        return outcome.returncode == 0 and not outcome.stderr and (text.startswith(expected + b"\n") if page == "root" else text == expected)

    def documented_change(old, new, language, page):
        if page not in previous_snapshots.get(language, {}):
            return False
        before = fixture_bytes(previous_snapshots, language, page)
        after = fixture_bytes(snapshots, language, page)
        if before == after or not fixture_matches(old, before, page) or not fixture_matches(new, after, page):
            return False
        return page != "root" or old.stdout[len(before):] == new.stdout[len(after):]

    differences, catalogue_changes = [], []
    checked = 0
    for language, pages in snapshots.items():
        for page in pages:
            operation = [] if page == "root" else page.split()
            expected = fixture_bytes(snapshots, language, page)
            for arguments in ([f"--lang={language}", *operation, "--help"], [*operation, "-h", "--lang", language]):
                assert not any(word == "dashboard" for word in arguments)
                old, new = (invoke(binary, arguments) for binary in binaries.values())
                checked += 1
                if not compare_rows(old, new):
                    row = {"arguments": arguments, "previousCode": old.returncode, "candidateCode": new.returncode,
                           "stdout": summarize_difference(old.stdout, new.stdout), "stderr": summarize_difference(old.stderr, new.stderr)}
                    (catalogue_changes if documented_change(old, new, language, page) else differences).append(row)
                if not fixture_matches(new, expected, page):
                    differences.append({"arguments": arguments, "candidateCode": new.returncode, "fixture": describe(expected),
                                        "candidate": describe(new.stdout), "stderr": summarize_difference(b"", new.stderr)})
    variants = [
        ("default-root", [], {"LANG": "de_CH.UTF-8", "LC_ALL": "de_CH.UTF-8"}),
        ("implicit-help", ["--help"], {}),
        ("separate-tool-and-workers", ["--lang=de", "--tool", "bazel", "cache", "--workers", "on", "clear", "--help"], {}),
        ("equals-flags-and-short-aliases", ["--lang=en", "--tool=semio", "run-many", "-t", "test", "-p", "a", "-h"], {}),
        ("child-arguments", ["--lang=de", "tools", "exec", "--help", "--", "--lang=en"], {}),
        ("environment-language", ["show", "projects", "--help"], {"SEMIO_LANGUAGE": "de", "LANGUAGE": "en"}),
        ("explicit-language", ["show", "targets", "--lang=en", "--help"], {"SEMIO_LANGUAGE": "de"}),
        ("test-alias", ["--lang=de", "test", "--affected", "--help"], {}),
    ]
    for name, arguments, overrides in variants:
        old, new = (invoke(binary, arguments, overrides) for binary in binaries.values())
        checked += 1
        if not compare_rows(old, new):
            row = {"variant": name, "arguments": arguments, "previousCode": old.returncode, "candidateCode": new.returncode,
                   "stdout": summarize_difference(old.stdout, new.stdout), "stderr": summarize_difference(old.stderr, new.stderr)}
            pages = {"default-root": ("de", "root"), "implicit-help": ("en", "root"),
                     "equals-flags-and-short-aliases": ("en", "run-many")}
            verified = name in pages and documented_change(old, new, *pages[name])
            (catalogue_changes if verified else differences).append(row)

    targets = ["root", "run", "test-file", "show projects", "tools exec", "cache verify", "fleet status", "conformance plan"]
    measures = {}
    for language in snapshots:
        for target in targets:
            arguments = ["--lang=" + language, *([] if target == "root" else target.split()), "--help"]
            samples = {name: [] for name in binaries}
            profiles = {}
            for name, binary in binaries.items():
                probe = invoke(binary, arguments, profile="1")
                assert probe.returncode == 0
                profiles[name] = {"fast": b"cli.fast.served" in probe.stderr, "runtime": b"door.runtime" in probe.stderr}
            for sample in range(args.runs + 2):
                order = tuple(binaries) if sample % 2 == 0 else tuple(reversed(binaries))
                for name in order:
                    start = time.perf_counter_ns()
                    outcome = invoke(binaries[name], arguments)
                    wall = (time.perf_counter_ns() - start) / 1e6
                    assert outcome.returncode == 0
                    if sample >= 2:
                        samples[name].append(wall)
            measures[f"{language} {target}"] = {name: {"medianMs": round(statistics.median(values), 3),
                                                       "p95Ms": round(sorted(values)[ceil(len(values) * .95) - 1], 3),
                                                       "samples": len(values), **profiles[name]}
                                                 for name, values in samples.items()}
    assert {name: digest(file) for name, file in binaries.items()} == identities
    print(json.dumps({"digests": identities, "cataloguePagesPerLanguage": len(snapshots["en"]), "routeInventoryPages": len(required),
                      "checked": checked, "differences": differences, "documentedCatalogueChanges": catalogue_changes, "measurements": measures}, ensure_ascii=False))
    return bool(differences)


if __name__ == "__main__":
    raise SystemExit(main())

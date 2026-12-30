"""🔌️ The one door of the five style kits to the staffage engine and to their output.

Facts of an asset (bone frames, rulers, studies) are cached under `🗑️generated` and rebuilt by the kit that needs them whenever the published asset or the script is newer, one builder at a time.
The engine is started with `repo tools exec`, which the runner refuses inside `repo capacity run` or any other runner: start kits and their shell scripts directly, never through one.
`STAFFAGE_STYLE_OUT=<folder>` redirects every written rendition to `<folder>/<category>/<slug>/🎭️styles/<style>/🔣️.json`; the catalog is then only read.

Usage: `python3 engine.py [<category>/<slug> …]` builds the facts of the eight houses (or of the assets named) for all five kits.

@see ./🧑‍🎨️rollout-brief.md
"""
import os
import shutil
import subprocess
import sys
import time
from contextlib import contextmanager
from pathlib import Path

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
CATALOG = ROOT / "🎓️teaching" / "🏛️architecture" / "🧍️staffage" / "🗂️catalog"
GENERATED = TICKET / "🗑️generated"
OUTPUT = "STAFFAGE_STYLE_OUT"
STALE_LOCK_S = 900


def command(script, *args):
    """▶️ The command that runs a TypeScript tool of a kit."""
    return ["repo", "tools", "exec", "--light", "bun", "--", str(script), *args]


@contextmanager
def _locked(cache):
    lock = cache.with_name(cache.name + ".lock")
    cache.parent.mkdir(parents=True, exist_ok=True)
    while True:
        try:
            lock.mkdir()
            break
        except FileExistsError:
            try:
                if time.time() - lock.stat().st_mtime > STALE_LOCK_S:
                    shutil.rmtree(lock, ignore_errors=True)
            except FileNotFoundError:
                pass
            time.sleep(1)
    try:
        yield
    finally:
        shutil.rmtree(lock, ignore_errors=True)


def _fresh(cache, sources):
    return cache.is_file() and cache.stat().st_size > 0 and all(cache.stat().st_mtime >= source.stat().st_mtime for source in sources)


def cached(cache, folder, script, *args, stdout=False):
    """♻️ The cache file of one fact of the asset `folder`, built by `script` when it is missing or older than the asset or the script; with `stdout` the output of the script is the file."""
    cache, script = Path(cache), Path(script)
    sources = (CATALOG / folder / "🔣️.json", script)
    if not cache.with_name(cache.name + ".lock").exists() and _fresh(cache, sources):
        return cache
    with _locked(cache):
        if not _fresh(cache, sources):
            started = time.time()
            cache.unlink(missing_ok=True)
            result = subprocess.run(command(script, *args), capture_output=True, text=True, encoding="utf-8")
            if result.returncode:
                raise SystemExit(f"{script.name} {' '.join(args)} failed ({result.returncode}):\n{result.stdout[-2000:]}{result.stderr[-4000:]}")
            if stdout:
                cache.write_text(result.stdout, encoding="utf-8")
            if not cache.is_file():
                raise SystemExit(f"{script.name} {' '.join(args)} wrote no {cache}")
            os.utime(cache, (started, started))
    return cache


def facts(kind, folder):
    """🦴️ The fact `kind` of the asset `folder` (`<category>/<slug>`): `goofy`, `aquarell`, `manga`, `retro`, `futuristic` or `futuristic-report`."""
    slug = folder.split("/")[-1]
    if kind in ("goofy", "aquarell"):
        return cached(GENERATED / kind / "frames" / f"{slug}.json", folder, TICKET / f"🧰️{kind}" / "frames.ts", folder)
    if kind == "manga":
        return cached(GENERATED / "manga" / "eval" / f"{slug}.json", folder, TICKET / "🧰️manga" / "eval.ts", folder)
    if kind == "retro":
        cache = GENERATED / "retro" / "houses" / f"study-{slug}.json"
        return cached(cache, folder, TICKET / "🧰️retro" / "retro-c-study.ts", folder, str(cache))
    inspect = TICKET / "🧰️futuristic" / "🔎️inspect-c.ts"
    if kind == "futuristic":
        return cached(GENERATED / "futuristic" / "inspect" / f"{slug}.json", folder, inspect, folder, "--json", stdout=True)
    return cached(GENERATED / "futuristic" / "inspect" / f"{slug}.txt", folder, inspect, folder, stdout=True)


def rendition(folder, style):
    """📄️ Where the rendition of an asset in a style is read from and written to."""
    published = CATALOG / folder / "🎭️styles" / style / "🔣️.json"
    out = os.environ.get(OUTPUT)
    if not out:
        return published, published
    target = Path(out).resolve() / folder / "🎭️styles" / style / "🔣️.json"
    return (target if target.is_file() else published), target


if __name__ == "__main__":
    houses = [f"🏠️houses/{path.name}" for path in sorted((CATALOG / "🏠️houses").iterdir()) if (path / "🔣️.json").is_file()]
    failed = []
    for folder in sys.argv[1:] or houses:
        for kind in ("goofy", "aquarell", "manga", "retro", "futuristic", "futuristic-report"):
            try:
                print(facts(kind, folder).relative_to(TICKET), flush=True)
            except SystemExit as error:
                failed.append(f"{kind} {folder}")
                print(error, flush=True)
    raise SystemExit(f"failed: {', '.join(failed)}" if failed else 0)

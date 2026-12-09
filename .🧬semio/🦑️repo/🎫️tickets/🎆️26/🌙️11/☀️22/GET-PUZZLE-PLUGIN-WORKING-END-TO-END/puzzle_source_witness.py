"""📋 Fingerprint the authored Puzzle, Store and control inputs shared by both guest targets."""

from hashlib import sha256
import os
from pathlib import Path
import re


MAKE_PATH = re.compile(r"(?:\\[ \t#:\\]|[^\s])+")
MAKE_ESCAPE = re.compile(r"\\([ \t#:\\])")


def depfile_sources(root, depfile):
    """🧭 Read the workspace paths Cargo published for the linked Wasm target."""
    rule = re.sub(r"\\\r?\n", " ", depfile.read_text(encoding="utf-8")).strip()
    target, separator, dependencies = rule.partition(": ")
    if not separator or "\n" in dependencies:
        raise ValueError(f"Expected one Cargo dependency rule in {depfile}")

    def path(token):
        name = MAKE_ESCAPE.sub(r"\1", token).replace("$$", "$")
        return Path(os.path.normpath(root / name))

    if path(target) != depfile.with_suffix(".wasm"):
        raise ValueError(f"Cargo dependency target differs from {depfile.with_suffix('.wasm')}")
    sources = {path(token) for token in MAKE_PATH.findall(dependencies)}
    if not sources or any(not source.is_relative_to(root) for source in sources):
        raise ValueError(f"Cargo dependency file has no confined workspace source set: {depfile}")
    return sources


def source_identity(root, inputs=(), depfile=None, compiled_only=False):
    """🔏 Hash selected authored inputs in a stable path order, with Rust sources limited to the Cargo closure when compiled_only."""
    watched = set(inputs)
    if depfile is not None:
        watched.update(depfile_sources(root, depfile))
    watched.update((
        root / "rust-toolchain.toml",
        root / ".cargo/config.toml",
        root / "🌎️hub/Cargo.toml",
        root / "🌎️hub/Cargo.lock",
        root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts",
    ))
    os_modules = root / "🧰️framework/🛍️products/💻️os/🔨️modules"
    plugin = os_modules / "🔌️plugin"
    if not compiled_only:
        watched.add(plugin / "🦀️.rs")
    trees = (
        root / "✏️s/🔌️plugins/🧩️puzzle",
        root / "🌎️hub/🧩️compositions/🧩️puzzle",
        root / "🧰️framework/🔨️modules/🧵️job",
        root / "🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn",
        root / "🧰️framework/🔨️modules/🌱️value",
        os_modules / "🏪️store",
        plugin / "🏛️ownership",
        plugin / "⚛️reactor",
        plugin / "📣️macros",
        plugin / "👥️peer",
        plugin / "🪜️maintenance-ladder",
        plugin / "👷️job/📨️emission/🎟️capture",
        plugin / "🧵️instance/📨️dispatch/📥️staging/📤️emit/🎟️original",
        plugin / "🧵️instance/📥️staging/🔒️close-ladder",
        plugin / "🧵️instance/🏪️stores/📥️staging/🚪️ingress",
    )
    for tree in trees:
        if not compiled_only:
            watched.update(tree.rglob("*.rs"))
        watched.update(tree.rglob("Cargo.toml"))
        watched.update(tree.rglob("*.wit"))
    return {
        path.relative_to(root).as_posix(): sha256(path.read_bytes()).hexdigest()
        for path in sorted(watched)
    }


def capture_source_identity(root, inputs, depfile):
    """🧷 Capture the retained Cargo closure when available before a new link."""
    try:
        return source_identity(root, inputs, depfile)
    except (FileNotFoundError, ValueError):
        print(f"Retained Cargo inputs unavailable at {depfile}; a new link must refresh the closure.", flush=True)
        return source_identity(root, inputs)


def require_source_identity(root, expected, inputs=(), depfile=None, baseline=None):
    """📚 Require the recorded contents for every source Cargo compiled, ignoring live edits to files outside the closure.

    A closure path missing from expected is checked against baseline, the snapshot digests taken before the build.
    """
    actual = source_identity(root, inputs, depfile, compiled_only=depfile is not None)
    if depfile is not None:
        expected = {**{name: baseline[name] for name in actual if name in (baseline or {})}, **expected}
        expected = {name: digest for name, digest in expected.items() if name in actual or not (root / name).is_file()}
    changed = sorted(name for name in actual.keys() | expected.keys()
                     if actual.get(name) != expected.get(name))
    if changed:
        raise SystemExit(f"{len(changed)} audited source paths changed: " + ", ".join(changed[:4]))

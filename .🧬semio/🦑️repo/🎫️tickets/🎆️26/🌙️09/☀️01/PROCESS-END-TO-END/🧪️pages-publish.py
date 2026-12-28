import sys
from pathlib import Path


PRESERVE = {".git", ".github", ".nojekyll", "CNAME", "LICENSE.md", "README.md"}
PREVIOUS_RELEASE = {
    "404.html", "a", "favicon.ico", "favicon.svg", "index.html", "packed-cores.json",
    "🖼️assets", "🧩️extension-modules", "🔌️plugin-modules", "🔖️favicon.ico", "🛡️favicon.svg",
    "THIRD-PARTY-NOTICES.txt",
}


def publish(stage, pages, backup):
    if len({stage, pages, backup}) != 3 or backup.exists():
        raise ValueError("Expected distinct stage and Pages directories and a new backup path")
    if not (pages / ".nojekyll").is_file() or not (stage / "index.html").is_file():
        raise ValueError("Expected an existing Pages checkout and a verified stage")
    incoming = {item.name for item in stage.iterdir()} - PRESERVE
    existing = {item.name for item in pages.iterdir()}
    conflicts = (incoming & existing) - PREVIOUS_RELEASE
    if conflicts:
        raise ValueError(f"Incoming release conflicts with existing files {sorted(conflicts)}")
    trash = sorted(existing & PREVIOUS_RELEASE)
    moves = [
        *((pages / name, backup / name) for name in trash),
        *((stage / name, pages / name) for name in sorted(incoming, key=lambda name: (name == "index.html", name))),
    ]

    backup.mkdir()
    completed = []
    try:
        for source, target in moves:
            if source.is_symlink() or target.exists() or target.is_symlink():
                raise ValueError(f"Refusing to move {source} to {target}")
            source.rename(target)
            completed.append((source, target))
    except BaseException:
        for source, target in reversed(completed):
            target.rename(source)
        backup.rmdir()
        raise
    print(f"Installed {len(incoming)} generated entries and saved {len(trash)} previous entries in {backup}")


if __name__ == "__main__":
    stage, pages, backup = (Path(arg).resolve() for arg in sys.argv[1:])
    publish(stage, pages, backup)

import json
import sys
from pathlib import Path


def main(workspace, snapshot, graph):
    """🔎️ Compare selected Cargo crate roots before the full receipt records consumed inputs."""
    workspace = Path(workspace).resolve()
    snapshot = Path(snapshot).resolve()
    graph = json.loads(Path(graph).read_text(encoding="utf-8"))
    sources = {Path(unit["target"]["src_path"]) for unit in graph["units"]}
    roots = sorted(path.relative_to(snapshot) for path in sources if path.is_relative_to(snapshot))
    if not roots:
        raise ValueError("The unit graph contains no roots in the selected snapshot")
    differences = [path for path in roots if not (workspace / path).is_file() or
                   (workspace / path).read_bytes() != (snapshot / path).read_bytes()]
    for path in differences:
        print(path)
    print(f"Compared {len(roots)} selected crate roots, {len(differences)} differ")
    return bool(differences)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))

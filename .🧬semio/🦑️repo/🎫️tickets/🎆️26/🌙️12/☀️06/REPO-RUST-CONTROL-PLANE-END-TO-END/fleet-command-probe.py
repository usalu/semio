"""Link a native command or MCP fixture against exact release unit artifacts."""

from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

RUSTC = ["repo", "tools", "exec", "--light", "rustc", "--"]
CRATES = (
    "semio-framework-agent-sessions",
    "semio-framework-repo-cli-launcher-context",
    "semio-framework-repo-fleet-identity",
    "semio-framework-repo-fleet-status-readers",
    "semio-framework-repo-js-regex",
    "semio-framework-process-machine-state",
)


def main():
    release = Path(sys.argv[1]).resolve(strict=True)
    route = sys.argv[2] if len(sys.argv) > 2 else "fleet"
    assert route in {"serve", "fleet", "mcp"}
    crates = ("semio-framework-repo-mcp",) if route == "mcp" else CRATES
    if route == "serve":
        crates = (*crates, "semio-framework-runtime-language")
    metadata = {}
    for package in crates:
        rust_name = package.replace("-", "_")
        choices = sorted((release / package).glob(f"*/out/lib{rust_name}-*.rmeta"))
        choices = [path for path in choices if path.name.endswith(f"-{path.parents[1].name}.rmeta")]
        metadata[rust_name], = choices
    if route != "mcp":
        readers = metadata["semio_framework_repo_fleet_status_readers"]
        header = subprocess.check_output([*RUSTC, "-Zls=root", str(readers)], encoding="utf-8")
        for crate in ("serde", "serde_json"):
            identity, = re.findall(rf"^\d+ ({crate}-\S+) hash ", header, re.MULTILINE)
            metadata[crate], = (release / crate).glob(f"*/out/lib{identity}.rmeta")
        metadata["machine_state"] = metadata.pop("semio_framework_process_machine_state")

    ticket = Path(__file__).parent
    with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="fleet-route-") as directory:
        stage = Path(directory)
        for out in release.glob("*/*/out"):
            for artifact in out.iterdir():
                if artifact.suffix not in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                    continue
                link = stage / artifact.name
                if not link.exists():
                    try:
                        link.symlink_to(artifact)
                    except OSError:
                        shutil.copyfile(artifact, link)
        runtime = stage / f"{route}-command-probe"
        driver = ticket / ("build-plan-mcp-probe.rs" if route == "mcp" else f"{route}-command-probe.rs")
        extern = [part for key, path in metadata.items() for artifact in (path, path.with_suffix(".rlib"))
                  for part in ("--extern", f"{key}={artifact}")]
        subprocess.run(
            [*RUSTC, "--edition=2021", "-L", f"dependency={stage}", *extern,
             str(driver), "-o", str(runtime)],
            check=True,
        )
        test, fixture = {
            "serve": ("serve-status-e2e.py", ["--fixture-probe"]),
            "fleet": ("fleet-readiness-e2e.py", []),
            "mcp": ("build-plan-mcp-e2e.py", ["--fixture-runner"]),
        }[route]
        subprocess.run([sys.executable, ticket / test, runtime, *fixture], check=True)


if __name__ == "__main__":
    main()

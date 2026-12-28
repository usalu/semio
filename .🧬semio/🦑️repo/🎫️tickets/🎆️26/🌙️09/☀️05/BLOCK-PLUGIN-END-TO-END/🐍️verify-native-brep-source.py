"""🧪️ Verify the mounted BRep native source after the active release and hub compile finish."""

import json
import os
from pathlib import Path
import subprocess
import sys
from time import monotonic, sleep
from uuid import uuid4

PREREQUISITES = (
    "20261228T010234344Z-58090-cm6yb0",
    "20261228T014702897Z-91604-glf61a",
)
MANIFEST = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml'
HUB_MANIFEST = "✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml"


def wait_for_current_builds(prerequisites):
    """⏳ Wait on the live repo runs so the native test can reuse the released capacity."""
    pending = set(prerequisites)
    last_report = monotonic()
    while pending:
        for receipt in list(pending):
            path = Path(".cache/f/runs") / receipt / "run.json"
            if not path.exists():
                raise RuntimeError(f"Missing prerequisite receipt {path}")
            state = json.loads(path.read_bytes())
            if state["state"] in {"finished", "failed", "cancelled", "canceled"}:
                print(f"{receipt} ended with {state.get('exitCode')}", flush=True)
                pending.remove(receipt)
                continue
            if state["state"] != "running":
                raise RuntimeError(f"Unknown repo run state in {path}")
            try:
                os.kill(state["pid"], 0)
            except ProcessLookupError:
                print(f"{receipt} process is gone", flush=True)
                pending.remove(receipt)
        if pending:
            if monotonic() - last_report >= 300:
                print(f"Native prerequisite still active: {sorted(pending)}", flush=True)
                last_report = monotonic()
            sleep(15)


def run_native(manifest, test, features, *, test_args=(), extra_env=None):
    """📦️ Use the managed shared prototype compiler and wait for its result."""
    environment = {**os.environ, "SEMIO_OFFLOAD": "never", **(extra_env or {})}
    environment.pop("SEMIO_REPO_SEAL", None)
    subprocess.run([
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
        "--", "test", "--manifest-path", manifest, *features, "--lib", test, *test_args,
    ], check=True, env=environment)


def main():
    """🧪️ Verify the source decoder and the mounted picker / publication."""
    mode = sys.argv[1] if len(sys.argv) > 1 else "source"
    editor_manifest = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
    if mode not in {"source", "editor", "publication", "chain", "browser-fixture", "circular", "elliptic", "spline", "axial", "capped", "periodic", "periodic-browser-fixture", "sphere-browser-fixture"}:
        raise ValueError(f"Unknown native verification mode {mode}")
    prerequisites = PREREQUISITES
    if mode in {"editor", "publication"}:
        prerequisites += ("20261228T015212537Z-43720-50ceak",)
    if mode == "publication":
        prerequisites += ("20261228T020837983Z-93589-q11wql",)
    if mode == "browser-fixture":
        prerequisites += ("20261228T035306536Z-92442-8wy5l1",)
    elif mode == "circular":
        prerequisites += ("20261228T062121439Z-95098-5vzrdb",)
    elif mode == "elliptic":
        prerequisites += ("20261228T062534048Z-9282-rk2g72",)
    elif mode == "spline":
        prerequisites += ("20261228T062831632Z-17538-5xxbq1",)
    elif mode == "axial":
        prerequisites += ("20261228T063350571Z-33986-xjc7ro",)
    elif mode == "capped":
        prerequisites += ("20261228T063853085Z-48998-ebcb19",)
    elif mode in {"periodic", "periodic-browser-fixture"}:
        prerequisites += ("20261228T064332852Z-63216-udu9i5",)
    elif mode == "sphere-browser-fixture":
        prerequisites += ("20261228T121216910Z-35567-h8oeoi",)
    print("Waiting on the BRep compilation prerequisites", flush=True)
    wait_for_current_builds(prerequisites)
    if mode in {"source", "chain"}:
        run_native(MANIFEST, "original_brep_keeps_its_source_through_admission_decode_and_cancel", ["--features", "owned-receiving"])
    if mode == "editor":
        run_native(editor_manifest, "picked_brep_preserves_exact_source_and_rejects_stale_or_cancelled_delivery", [])
    elif mode in {"publication", "chain"}:
        run_native(editor_manifest, "brep", [])
    elif mode in {"circular", "elliptic"}:
        run_native(HUB_MANIFEST,
                   f"{mode}_planar_trims_preserve_authored_curves_and_bound_preview_error", ["--features", "brep"])
    elif mode == "spline":
        run_native(HUB_MANIFEST,
                   "spline_planar_trim_preserves_exact_source_and_bounds_the_preview", ["--features", "brep"])
    elif mode == "axial":
        run_native(HUB_MANIFEST,
                   "axial_cylinder_and_cone_sheets_preserve_the_original_brep", ["--features", "brep"])
    elif mode == "capped":
        run_native(HUB_MANIFEST,
                   "capped_", ["--features", "brep"])
    elif mode == "periodic":
        run_native(HUB_MANIFEST, "capped_periodic_cylinder_shares_the_seam_and_fits_the_preview_budget", ["--features", "brep"])
    elif mode in {"browser-fixture", "periodic-browser-fixture", "sphere-browser-fixture"}:
        fixtures = {
            "browser-fixture": ("Window", "write_through_hole_browser_fixture", "SEMIO_BREP_THROUGH_HOLE_CARRIER"),
            "periodic-browser-fixture": ("Cylinder", "write_periodic_cylinder_browser_fixture", "SEMIO_BREP_PERIODIC_CARRIER"),
            "sphere-browser-fixture": ("Sphere", "complete_sphere_is_closed_and_retains_its_exact_source", "SEMIO_BREP_SPHERE_CARRIER"),
        }
        if mode == "periodic-browser-fixture":
            run_native(HUB_MANIFEST, "capped_periodic_cylinder_shares_the_seam_and_fits_the_preview_budget", ["--features", "brep"])
        name, test, variable = fixtures[mode]
        output = Path(__file__).resolve().parent / "🗑️generated" / f"{name}-{uuid4().hex}.sbrep"
        output.parent.mkdir(exist_ok=True)
        test_args = () if mode == "sphere-browser-fixture" else ("--", "--ignored")
        run_native(HUB_MANIFEST, test, ["--features", "brep"], test_args=test_args, extra_env={variable: str(output)})
        if not output.is_file():
            raise FileNotFoundError(output)
        print(output, flush=True)


if __name__ == "__main__":
    main()

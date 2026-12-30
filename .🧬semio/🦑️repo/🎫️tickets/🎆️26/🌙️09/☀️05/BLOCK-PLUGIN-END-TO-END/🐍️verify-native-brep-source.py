"""🧪️ Verify the native BRep source, picker, publication and carrier fixtures."""

from hashlib import sha256
import os
from pathlib import Path
import subprocess
import sys
from uuid import uuid4

MANIFEST = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml'
HUB_MANIFEST = "✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml"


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
    if mode in {"source", "chain"}:
        run_native(MANIFEST, "original_brep_", ["--features", "owned-receiving"])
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
        payload = output.read_bytes()
        print(output, flush=True)
        print(f"{name} {len(payload)} {sha256(payload).hexdigest()}", flush=True)


if __name__ == "__main__":
    main()

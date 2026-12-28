"""🔌️ Run the Block3D to Puzzle3D native contract checks when the queued builds release capacity."""

import os
from pathlib import Path
import runpy
import subprocess
import sys


def main():
    """🧪️ Verify the producer and both Puzzle3D entry points through the managed compiler."""
    wait_for_builds = runpy.run_path(str(Path(__file__).with_name("🐍️verify-native-brep-source.py")))["wait_for_current_builds"]
    files_only = "--files" in sys.argv[1:]
    portable = "--portable" in sys.argv[1:]
    portable_editor = "--portable-editor" in sys.argv[1:]
    metadata = "--metadata" in sys.argv[1:]
    zip_encoder = "--zip-encoder" in sys.argv[1:]
    predecessors = (
        ["20261228T101806557Z-82070-fye9at"] if zip_encoder else
        ["20261228T100316505Z-15718-ly83dp"] if metadata else
        ["20261228T100003300Z-5860-yacus5"] if portable_editor else
        ["20261228T085525311Z-28713-n0sx8b"] if portable else
        ["20261228T073741622Z-7060-a7ssx0"] if files_only else
        ["20261228T060931124Z-32378-lcx3lc", "20261228T070552248Z-21540-wcqvqi"]
    )
    wait_for_builds(predecessors)
    environment = {**os.environ, "SEMIO_OFFLOAD": "never"}
    environment.pop("SEMIO_REPO_SEAL", None)
    tests = [
        ("semio-s-artifact-block-3d-io-write", "--lib", "puzzle3d_catalog_projection"),
        ("semio-s-artifact-block-3d-editor", "--lib", "export_media_catalog_out"),
        ("semio-s-artifact-block-3d-editor", "--lib", "puzzle3d_catalog_file"),
        ("semio-s-artifact-puzzle-3d-io", "--lib", "block_catalog_metadata"),
        ("semio-s-artifact-puzzle-3d-editor", "--test=editor-panels", "kit_in_import_media"),
        ("semio-s-artifact-puzzle-3d-editor", "--test=editor-panels", "puzzle3d_catalog_file"),
    ]
    if zip_encoder:
        tests = [
            ("semio-s-artifact-stdio-zip", "--lib", "zip_store_round_trip"),
            ("semio-s-artifact-stdio-zip", "--lib", "zip_deflate_round_trip"),
            ("semio-s-artifact-stdio-zip", "--lib", "header_fidelity_fixture_survives_exactly"),
        ]
    if metadata:
        tests = [
            ("semio-s-artifact-puzzle-3d-model", "--lib", "sqlite_snapshot_puzzle3d"),
            ("semio-s-artifact-puzzle-3d-io", "--lib", "block_catalog_metadata"),
            ("semio-s-artifact-puzzle-3d", "--lib", "design_parity_schema"),
        ]
    if portable_editor:
        tests = [("semio-s-artifact-puzzle-3d-editor", "--test=editor-panels", "puzzle3d_catalog_file_and_kit_in_import_media_restore_portable_glbs")]
    if portable:
        tests = [
            ("semio-s-artifact-block-3d-io-write", "--lib", "puzzle3d_catalog_projection"),
            ("semio-s-artifact-puzzle-3d-io", "--lib", "restores_exact_glbs_and_rejects_unowned_portable_members"),
        ]
    failed = []
    for package, target, test in tests:
        if not (portable or portable_editor or metadata or zip_encoder) and files_only != (test == "puzzle3d_catalog_file"):
            continue
        outcome = subprocess.run([
            "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
            "--", "test", "--package", package, target, test,
        ], check=False, env=environment)
        if outcome.returncode:
            failed.append(f"{package}/{test}: {outcome.returncode}")
    if failed:
        raise SystemExit("\n".join(failed))


if __name__ == "__main__":
    main()

"""🎬️ Run the accepted Shooting release through to the local Pages checkout."""

from argparse import ArgumentParser
from pathlib import Path
import runpy
import time

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
BASELINE = "a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673"
BROWSER_CASES = ("geometry", "layer-opacity", "shot-assembly", "shot-cutter", "shot-brep", "shot-polyhedron", "shot-spheres")


def current_sources(stage):
    """🎨️ Binds the assembly renderer and its cutter imports to a fresh web release."""
    settings = stage["main"].__globals__
    ui = settings["WORKSPACE"] / "🧰️framework/🔨️modules/🖱️ui"
    host = ui / "🎯️targets/⚛️react/🔌️host-ports"
    return [
        *settings["SOURCES"],
        *(settings["ELEMENTS"] / name for name in (
            "📚️DocumentLibrary/📄️files/🟦️.ts", "📚️DocumentLibrary/🪝️shell/💾️backup-notice/🟦️.tsx",
            "📚️DocumentLibrary/🪝️shell/🤝️takeover/🟦️.ts",
        )),
        *(settings["OS_MODULES"] / "🏪️store/🌐️browser-store" / name for name in (
            "🔒️custody/🟦️.ts", "🔒️custody/🔄️sweep/🟦️.ts", "🔒️custody/🧱️active/🟦️.ts",
            "🔒️custody/🧹️recovery/🟦️.ts", "🧾️record-page/🟦️.ts",
        )),
        *(settings["OS_MODULES"] / "📡️spr/🧵️channel/📦️archive/📦️portable/🏷️file" / name for name in ("🟦️.ts", "🧬️schema/🔣️.json")),
        settings["ELEMENTS"] / "🖼️IconRenderHost/🚚️request/🟦️.ts",
        settings["ELEMENTS"] / "🏛️ShellHost/🏁️operation-settle/📥️handoff/intake.ts",
        *(settings["ELEMENTS"] / "🌐️World3dHost" / name for name in (
            "🟦️.tsx", "🌍️scene-lanes/🟦️.ts", "🔭️scene-schema/🟦️.ts", "🧱️instance-layers/🟦️.tsx",
            "🧱️instance-layers/🧊️instance-node/🟦️.tsx", "🧱️instance-layers/🧩️merged-layer/🟦️.tsx",
            "🧱️instance-layers/🧶️texture-retry/🟦️.ts", "🎨️mesh-render/🟦️.tsx",
            "🎨️mesh-render/🌫️instance-opacity/🟦️.ts", "🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts",
            "🎨️mesh-render/📦️mesh-body/🟦️.ts", "🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts",
            "🎨️mesh-render/🖼️image-store/🟦️.ts", "🎨️mesh-render/🧶️surface-material/🟦️.ts",
            "🎨️mesh-render/🧶️surface-material/🧬️texture-fallbacks.json",
            "🧩️glb-surface/🟦️.tsx", "🧩️glb-surface/🎨️material/🟦️.ts",
            "🎞️rig/🟦️.tsx", "🎞️rig/📖️reading/🟦️.ts", "🎞️rig/🧬️lane/🟦️.ts", "🎞️rig/⏯️transport/🟦️.ts",
            "🎞️rig/🎛️transport-bar/🟦️.tsx", "🎞️rig/🎨️variants/🟦️.ts", "🎞️rig/🎭️stage/🟦️.ts",
            "🎞️rig/🎭️stage/🦵️draw/🟦️.ts", "🎞️rig/📍️rest-pose/🔣️.json", "🎞️rig/📍️rest-pose/🟦️.ts",
            "🎞️rig/📷️view/🟦️.ts", "🎞️rig/🔲️drawn/🟦️.ts", "🎞️rig/🦴️pose/🟦️.ts",
            "🎞️rig/🦴️pose/🦵️influences/🟦️.ts", "🎞️rig/🦵️gpu-skin/🟦️.ts",
            "⌨️keyboard/🟦️.ts", "⏳️mesh-loading/🟦️.tsx", "🌐️http-mesh-transfer/🟦️.ts", "🫙️byte-file-source/🟦️.ts",
            "🌘️ambient-occlusion/🎬️scene/🟦️.tsx", "🌘️ambient-occlusion/🟦️.ts", "🌤️view-environment/🟦️.ts",
            "🌤️view-environment/🟦️.tsx", "🎮️canvas-device/🟦️.ts", "🎯️marquee-and-bridges/🟦️.tsx",
            "👆️pointer-and-drop/🔶️active-utility/🟦️.ts", "👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts",
            "📐️working-plane/🟦️.ts", "🔗️instance-selection/🟦️.ts", "🗂️catalogue-drop/🟦️.tsx",
            "🛤️tool-run-trace-lane/🟦️.tsx", "🪟️status-rail/🟦️.tsx",
        )),
        ui / "🎬️scene/📏️world3d-modelling/🟦️.ts",
        ui / "🎬️scene/🧬️schema/📏️world3d-modelling/🔣️.json",
        ui / "🎨️styling/🌓️theme/🧊️icon-render/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/✂️half-space/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/🪈️cylinder/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/🔺️cone/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/🍩️torus/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/📦️box/🟦️.ts",
        ui / "🎬️scene/📐️math/🧊️brep/🔷️polyhedron/🟦️.ts",
        *(settings["WORKSPACE"] / "🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange" / name
          for name in ("topology.cjs", "glb-assembly.ts", "glb-attachments.ts")),
        *(host / name for name in (
            "🟦️.tsx", "🖼️raster/🟦️.ts", "✂️section-cut/🟦️.ts", "🧊️scene-objects/🟦️.ts",
            "📦️model-cache/🟦️.ts", "📦️model-cache/🧊️estimate/🟦️.ts",
            "🖋️drawing/🟦️.ts", "🖋️drawing/🧊️model/🟦️.ts", "🖋️drawing/✂️section/🟦️.ts", "🖋️drawing/✂️section/🪈️cylinder/🟦️.ts",
            "🖋️drawing/✂️section/🪈️cylinder/bore-section.ts",
            "🖋️drawing/✂️section/🔺️cone/🟦️.ts", "🖋️drawing/✂️section/🔺️cone/base-section.ts", "🖋️drawing/✂️section/🍩️torus/🟦️.ts", "🖋️drawing/✂️section/🍩️torus/offset.ts",
            "🖋️drawing/✂️section/🍩️torus/oblique.ts", "🖋️drawing/✂️section/🍩️torus/intervals.ts", "🖋️drawing/✂️section/🌐️sphere/🟦️.ts", "🖋️drawing/✂️section/🌐️sphere/cavities.ts", "🖋️drawing/✂️section/🌐️sphere/disk-difference.ts", "🖋️drawing/✂️section/📐️conic/🟦️.ts", "🖋️drawing/✂️section/📐️analytic/🟦️.ts", "🖋️drawing/✂️section/🔷️polyhedron/🟦️.ts",
            "🖋️drawing/🔭️view/🟦️.ts", "📐️line-visibility/🟦️.ts", "🖋️drawing/🔭️view/🎞️fit/🟦️.ts", "🖋️drawing/📤️svg/🟦️.ts", "🖋️drawing/🗂️layers/🟦️.ts",
            "🔪️solid-cut/🟦️.ts", "🔪️solid-cut/🧩️placed/🟦️.ts", "🔪️solid-cut/⛰️convex/🟦️.ts", "🔪️solid-cut/📦️box-mesh/🟦️.ts", "🔪️solid-cut/🔷️planar-mesh/🟦️.ts", "🔪️solid-cut/🌐️sphere-source/🟦️.ts", "🔪️solid-cut/🌐️sphere-source/contact.ts", "🔪️solid-cut/🌐️sphere-cut/🟦️.ts", "🔪️solid-cut/🌐️sphere-cut/multi-cut.ts", "🔪️solid-cut/🌐️sphere-cut/opposed-cut.ts", "🔪️solid-cut/🌐️sphere-cut/multi-axis-cut.ts", "🔪️solid-cut/🌐️sphere-cut/float32-hull.ts", "🔪️solid-cut/🌐️sphere-cut/sphere-union.ts", "🔪️solid-cut/🌐️sphere-cut/enclosed-union.ts", "🔪️solid-cut/🌐️sphere-cut/interacting-cut.ts", "🔪️solid-cut/🌐️sphere-cut/transverse-overlap.ts", "🔪️solid-cut/🌐️sphere-cut/triple-cut.ts",
            "🔪️solid-cut/🌐️sphere-cut/overlap-cavities.ts", "🔪️solid-cut/🕳️box-bore/🟦️.ts",
            "🔪️solid-cut/🪈️cylinder-source/🟦️.ts", "🔪️solid-cut/🧩️placed/box-bore.ts",
        )),
    ]


def current_native_sources(stage):
    """🔏️ Requires the component provenance to include both authored scene adapters and their cap codec."""
    settings = stage["main"].__globals__
    editor = settings["COMMANDS"].parent
    ui_scene = settings["WORKSPACE"] / "🧰️framework/🔨️modules/🖱️ui/🎬️scene"
    return [
        *settings["NATIVE_SOURCES"],
        editor / "🎚️config/🚪️io/💾️binary/🦀️.rs",
        editor / "🎭️modes/✏️edit/🪟️windows/🎥️scene/🦀️.rs",
        editor.parent / "👁️viewer/🎭️modes/👁️view/🪟️windows/🎥️scene/🦀️.rs",
        ui_scene / "📏️world3d-modelling/🎯️interaction-options/🦀️.rs",
    ]


def main(argv=None):
    parser = ArgumentParser(description=__doc__)
    producer = parser.add_mutually_exclusive_group(required=True)
    producer.add_argument("--native-status", type=Path)
    producer.add_argument("--native-core-sha256", help="Digest of the independently verified, published browser core")
    parser.add_argument("--publisher", required=True, type=Path)
    parser.add_argument("--site-snapshot", type=Path)
    parser.add_argument("--site-patch", type=Path)
    parser.add_argument("--prior", type=Path, default=GENERATED / "b/.semio-site.json")
    parser.add_argument("--prior-sha256", default=BASELINE)
    args = parser.parse_args(argv)

    release = runpy.run_path(str(TICKET / "release-after-native.py"))
    stage = runpy.run_path(str(TICKET / "stage-accessibility-update.py"))
    acceptance = runpy.run_path(str(TICKET / "accept-startup-update.py"))
    stage_settings = stage["main"].__globals__
    stage_settings["SOURCES"] = current_sources(stage)
    stage_settings["NATIVE_SOURCES"] = current_native_sources(stage)
    stage_settings["BASELINE"] = args.prior.resolve(strict=True)
    stage_settings["BASELINE_SHA"] = args.prior_sha256
    if release["sha"](stage_settings["BASELINE"]) != args.prior_sha256:
        raise ValueError("The supplied prior receipt differs from its verified digest")
    if args.native_status is not None:
        print("Waiting for the fresh Shooting browser component", flush=True)
        release["wait_for_native"](args.native_status)
        stage_pin = ["--after-native", str(args.native_status)]
        install_pin = ["--native-status", str(args.native_status)]
    else:
        stage_pin = install_pin = ["--native-core-sha256", args.native_core_sha256]

    site_pin = ["--site-snapshot", str(args.site_snapshot)] if args.site_snapshot else []
    if args.site_patch:
        site_pin.extend(("--site-patch", str(args.site_patch)))
    candidate, checkpoint = stage["main"]([
        "--current-library", *stage_pin, *site_pin, "--stage-checkpoint", str(GENERATED / "b4-stage.json"),
    ])
    staged = acceptance["sha"](candidate / ".semio-site.json")
    checkpoint_sha = release["sha"](checkpoint)
    release["verify_stage_inputs"](stage["WORKSPACE"], checkpoint, checkpoint_sha, candidate, staged)

    release["run"]([
        *release["BROWSER"], *release["PYTHON"], TICKET / "run-browser-acceptance.py", candidate,
        "--receipt-sha256", staged, *(argument for case in BROWSER_CASES for argument in ("--case", case)),
    ])

    attempt = time.time_ns()
    journey_output = GENERATED / f"j-{attempt:x}"
    verified = acceptance["main"]([
        "--sibling", str(stage["SIBLING"]), "--candidate", str(candidate), "--journey-output", str(journey_output),
    ])
    if verified != staged:
        raise ValueError("The accepted package differs from the staged package")
    installer = runpy.run_path(str(TICKET / "install-accepted-pages.py"))
    installer["main"]([
        *install_pin, "--sibling", str(stage["SIBLING"]),
        "--candidate", str(candidate), "--candidate-sha256", staged, "--core", str(stage["CORE"]),
        "--destination", str(stage["WORKSPACE"].parent / "3d-to-2d.semio-tech.com"),
        "--prior", str(stage_settings["BASELINE"]), "--prior-sha256", stage_settings["BASELINE_SHA"],
        "--publisher", str(args.publisher), "--plan", str(GENERATED / f"p-{attempt:x}.log"),
        "--journey-output", str(journey_output),
        "--stage-inputs", str(checkpoint), checkpoint_sha,
    ], accepted_run={"startedAtMs": attempt // 1_000_000, "receiptSha256": verified})


if __name__ == "__main__":
    main()

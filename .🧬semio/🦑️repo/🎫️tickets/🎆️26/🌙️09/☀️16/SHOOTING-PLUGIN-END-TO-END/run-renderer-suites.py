"""🧪 Runs the renderer test files this ticket touched, in one `repo test-file` call."""
import subprocess, sys

engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
tests, elements = f"{engine}/🧪️tests", f"{engine}/🧱️elements"
files = [
    *(f"{tests}/{name}/🟦️.ts" for name in ["🧭️command-funnel", "🛬️natural-file-drop", "🛬️picked-files", "🛠️tool-shortcuts", "🗞️wgpu-typed-operation-reply", "🧵️operation-tasks", "🏁️operation-fault-settle", "🔔️dropped-host-effects"]),
    f"{tests}/🔌️plugin-runtime-suite/🟦️.tsx",
    f"{elements}/🛠️ShellHelpers/🛬️file-drop-port/🧪️tests/🟦️.ts",
    f"{elements}/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts",
    f"{elements}/🏛️ShellHost/⚡️host-effects/🎛️view-state-effects/🧪️tests/tool-notify.test.ts",
    f"{elements}/🌐️World3dHost/🧪️tests/🟠️catalogue-drop/🟦️.tsx",
    f"{elements}/🖼️IconRenderHost/🧪️tests/🖼️frame-presentation/🟦️.tsx",
    f"{elements}/🔌️PluginRuntime/📬️typed-result/fault-notices.test.ts",
]
sys.exit(subprocess.run(["repo", "--language=en", "test-file", *(sys.argv[1:] or files)], check=False).returncode)

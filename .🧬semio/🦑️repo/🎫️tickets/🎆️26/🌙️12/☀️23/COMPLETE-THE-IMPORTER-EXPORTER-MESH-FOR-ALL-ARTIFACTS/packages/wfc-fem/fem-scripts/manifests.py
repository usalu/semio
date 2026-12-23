"""Adds the stdio dependencies of the exchange modules to both FEM artifact workspaces and io packages."""
root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
S = "../../../🗄️stdio/🗿️artifacts"
D = f"{S}/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing"
X = f"{S}/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
PATHS = {
    "semio-framework-diagnostic": "../../../../../🧰️framework/🔨️modules/⚠️diagnostic/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-dxf": f"{S}/🖋️dxf/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-semio-drawing": f"{D}/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-semio-drawing-export": f"{D}/🚪️io/📤️export/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-semio-drawing-pdf-export": f"{D}/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-xlsx-base": f"{X}/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-xlsx-base-model": f"{X}/🧬️schema/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-zip": f"{S}/🎒️zip/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-semio-base": f"{S}/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-semio-mesh": f"{S}/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-dwg-geometry": f"{S}/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧬️schema/🧮️geometry/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-dwg-read": f"{S}/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📥️import/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-dwg-write": f"{S}/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-ifc4x3-fem": f"{S}/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🏗️fem/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-ifc4x3-step": f"{S}/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧾️step/📦️packages/🦀️rust",
    "semio-s-fem-analyses-model": "../../../../🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🗂️model/📦️packages/🦀️rust",
    "semio-s-fem-model": "../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/📦️packages/🦀️rust",
}
NEEDED = {
    "◻️2d": ["semio-s-artifact-stdio-dxf", "semio-s-artifact-stdio-semio-drawing", "semio-s-artifact-stdio-semio-drawing-export", "semio-s-artifact-stdio-semio-drawing-pdf-export", "semio-s-artifact-stdio-xlsx-base", "semio-s-artifact-stdio-xlsx-base-model", "semio-s-artifact-stdio-zip"],
    "🧊️3d": ["semio-s-artifact-stdio-dxf", "semio-s-artifact-stdio-semio-base", "semio-s-artifact-stdio-semio-mesh", "semio-s-artifact-stdio-xlsx-base", "semio-s-artifact-stdio-xlsx-base-model", "semio-s-artifact-stdio-zip",
        "semio-s-artifact-stdio-dwg-geometry", "semio-s-artifact-stdio-dwg-read", "semio-s-artifact-stdio-dwg-write", "semio-s-artifact-stdio-ifc4x3-fem", "semio-s-artifact-stdio-ifc4x3-step", "semio-s-fem-analyses-model", "semio-s-fem-model"],
}
for artifact, needed in NEEDED.items():
    workspace = f"{root}/{artifact}/Cargo.toml"
    package = f"{root}/{artifact}/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/📦️packages/🦀️rust/Cargo.toml"
    ws = open(workspace).read()
    for name in needed + ["semio-framework-diagnostic"]:
        path = PATHS[name]
        assert __import__("os").path.isfile(f"{root}/{artifact}/{path}/Cargo.toml"), path
        if f"[workspace.dependencies.{name}]" not in ws:
            ws = ws.replace("[workspace.lints.rust]", f'[workspace.dependencies.{name}]\npath = "{path}"\n\n[workspace.lints.rust]', 1)
    open(workspace, "w").write(ws)
    pk = open(package).read()
    head, tail = pk.split("[dev-dependencies]", 1)
    tail = "".join(line for line in tail.splitlines(True) if not any(line.startswith(f"{name} = {{ workspace = true }}") for name in needed))
    for name in needed:
        if f"{name} = " not in head:
            head = head.rstrip("\n") + f"\n{name} = {{ workspace = true }}\n\n"
    open(package, "w").write(head + "[dev-dependencies]" + tail)

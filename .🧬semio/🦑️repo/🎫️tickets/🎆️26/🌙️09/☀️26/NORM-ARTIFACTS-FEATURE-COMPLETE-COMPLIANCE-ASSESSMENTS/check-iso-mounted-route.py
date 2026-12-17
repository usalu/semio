"""🧭 Check the recovered mounted ISO route and hidden STEP action boundary."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any"
editor = (base / "✏️editor/🦀️.rs").read_text()
button = (base / "🖐️handcrafted/🪟️windows/📐️geometry/🦀️.rs").read_text()
route = (base / "✏️editor/📤️ifc-geometry-route/🦀️.rs").read_text()
worker = (base / "✏️editor/🎮️commands/📤️export-ifc-geometry/🦀️.rs").read_text()
checks = {
    "selected geometry reaches IFC action": all(s in button for s in ["context.surface.editable()", "exportIfcGeometry", '"geometryId", ui_value_text(&geometry)']),
    "IFC manifest and factory are registered": all(s in editor for s in ['new_catalog("exportIfcGeometry"', 'action_interactive_job("exportIfcGeometry"', 'registry.register(ifc_geometry_route::IsoGeometryExportFactory']),
    "IFC original job uses retained work": all(s in editor for s in ['Iso16757Command::ExportIfcGeometry', 'admit_retained_tool_producer', 'GeometryIfcWork::new']),
    "IFC factory matches tool": 'pub const TOOL_ID: &str = "exportIfcGeometry"' in route and 'impl ArtifactCommandWork<App> for GeometryIfcWork' in worker,
    "STEP has typed decoder but no public action": '"exportStepGeometry" => step_geometry_export_action' in editor and 'new_catalog("exportStepGeometry"' not in editor and 'action_interactive_job("exportStepGeometry"' not in editor,
}
for name, passed in checks.items():
    print(name, "ok" if passed else "FAIL")
assert all(checks.values())

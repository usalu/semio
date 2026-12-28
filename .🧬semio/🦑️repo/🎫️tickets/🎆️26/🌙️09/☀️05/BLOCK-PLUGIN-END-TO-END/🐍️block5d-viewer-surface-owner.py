from pathlib import Path
import json,re,sys
r=Path("✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows")
fixture=json.loads(Path(__file__).with_name("🧫️block5d-viewer-surface-owner.json").read_text())
for row in fixture["cases"]:
    text=(r/row["window"]/"🦀️.rs").read_text()
    target="semio_plugin::scene_surface(BODY_KEY, semio_plugin::app::SurfaceKind::"+row["sceneKind"]
    assert text.count(target)==1,(row["window"],"scene owner")
    if row["declarationKind"]: assert "surface_kind: SurfaceKind::"+row["declarationKind"] in text
print("two viewer surface owner cases pass")

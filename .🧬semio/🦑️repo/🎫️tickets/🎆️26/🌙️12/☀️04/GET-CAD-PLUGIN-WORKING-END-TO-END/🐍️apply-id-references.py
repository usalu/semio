"""Updates every reference to the renamed attribute ids and the concrete typologies (idempotent)."""
S = "/Users/ueli/Documents/semio/✏️s/"
A = "🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/"
V = "🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/📐️geometry/🧪️tests/🧪️semio-tech-cad-js-core-vec/"
edits = {
V + "🧊️validation-geometry-and-metadata/🟦️.ts": [('loadAttributeDefinition("spatial.shape.opening")', 'loadAttributeDefinition("aec.building.opening")')],
V + "📏️vec-and-model-definition-catalogs/🟦️.ts": [('loadAttributeDefinition("spatial.shape.material")', 'loadAttributeDefinition("aec.building.material")')],
A + "✏️editor/⚙️engine/🧬️typology/🧪️tests/🔬️unit/🦀️.rs": [
  ('vec!["spatial.shape.material", "spatial.shape.opening"]', 'vec!["aec.building.material", "aec.building.opening"]'),
  ('row.id == "spatial.shape.material"', 'row.id == "aec.building.material"'),
  ('    assert!(list_typologies_for_model_definition("aec.building.concrete").is_empty());\n',
   '    let concrete: Vec<&str> = list_typologies_for_model_definition("aec.building.concrete").into_iter().map(|row| row.id.as_str()).collect();\n    assert_eq!(concrete, vec!["building.mushroomcolumn", "building.wall"]);\n')],
A + "📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🔀️transformations/🔀️from_geometry/🔣️transformation-c2f9ef.json": [('["opening", "spatial.shape.opening"]', '["opening", "aec.building.opening", "aec.building.structure.opening"]')],
}
for f, subs in edits.items():
    s = open(S + f, encoding="utf-8").read()
    for a, b in subs:
        if a in s: s = s.replace(a, b)
        else: assert b in s, (f, a)
    open(S + f, "w", encoding="utf-8").write(s)
print("ok")

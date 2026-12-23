@capability-lowpoly-1-io
@no-oracle-lowpoly-io-native-round-trip
@comparison-ordered-json-v1
Feature: Round-trip the lowpoly document through the stdio formats the Rust IO layer declares
  The native carriers (`json`, `txt`) return the committed document member for member. The model formats (`dwg`, `dxf`, `gltf`, `obj`, `ply`, `stl`)
  cannot carry a document; they return its surface: the same world-space vertex positions after export and import. `las` is export only and
  `png` is covered by the sibling `📷️io-lowpoly-png-1` case. Every row uses the committed fixture
  `shared://🔀️io-lowpoly-1/💠️lowpoly-snapshot.json`.

  @id-roundtrip
  @level-long
  @mode-round-trip
  Scenario Outline: Export the committed document through <format> and import it back
    Given the committed lowpoly document
      """
      {
        "format": "<format>",
        "document": "shared://🔀️io-lowpoly-1/💠️lowpoly-snapshot.json"
      }
      """
    When it is exported through this subset's own `serialize_bytes` for <format> and the produced bytes are imported back through the matching `deserialize_bytes`
    Then the re-imported <compared> equals that of the committed original
    Examples:
      | id   | format | compared |
      | dwg  | dwg    | surface  |
      | dxf  | dxf    | surface  |
      | gltf | gltf   | surface  |
      | json | json   | document |
      | obj  | obj    | surface  |
      | ply  | ply    | surface  |
      | stl  | stl    | surface  |
      | txt  | txt    | document |

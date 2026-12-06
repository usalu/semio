@capability-din4108-1-scene
@no-oracle-din4108-scene-projection-laws
@comparison-ordered-json-v1
Feature: DIN 4108 structural scene
  The building-envelope snapshot and its check report project to a deterministic, locale-free 3D scene, a set of 2D diagrams and drag handles. Each row names one entity of the committed default dwelling and the kind, drag handle count and diagram count the production projection must give it; the vectors are written by hand from the entity model (an element is a wall assembly with one grip per layer thickness, a zone a floor plate, a thermal bridge a line with length and psi grips).

  The finer laws (temperature profile against a numpy nodal solve, Glaser profile, U-value bars, check routing, drying reserve) are asserted by the Rust unit tests of the scene crate against its independent numpy oracle `🔮️oracles/🐍️.py`.

  @id-scene-law
  @level-quick
  @mode-conformance
  Scenario Outline: the entity <entity> of the default dwelling projects to its kind, handles and diagrams
    Given the committed document shared://📄️documents/📍️compliant/🔣️.json
    When the scene is projected
    Then entity "<entity>" is of kind "<kind>" with <handles> handles and <diagrams> diagrams
    Examples:
      | id | entity | kind | handles | diagrams |
      | wall-north | wall-north | solid | 4 | 3 |
      | roof | roof | solid | 3 | 3 |
      | floor-ground | floor-ground | solid | 3 | 2 |
      | zone-living | zone-living | solid | 0 | 1 |
      | zone-utility | zone-utility | solid | 0 | 1 |
      | tb-window-reveal | tb-window-reveal | member | 2 | 1 |
      | tb-eaves | tb-eaves | member | 2 | 1 |

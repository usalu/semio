@capability-staffage-houses
@oracle-python-jsonschema-staffage-houses
@comparison-ordered-json-v1
Feature: A house has the 1:500 drawing set of ruling 13: a floor plan per storey, a section through the cantilever and a site plan with name, north arrow and levels
  At 1:500 the drawing set of a house holds one floor plan per storey, a section with a section plane and cut shapes through the cantilever, the four elevations and a site plan. The site plan carries the house
  name in English and German (ignoring case), a north arrow (a shape whose id names a north arrow or needle together with the text N) and signed level figures with a decimal point in English and a decimal comma in German.
  Every missing part is a `house-drawings` finding of the owned validator with the key of the rule, a path and an English and German message; a missing site plan is reported once, not once per annotation.
  The section plane must also run through a cantilever: the cantilever members are the extruded and box solids of the 1:500 body on a cantilever bone and the structure members of such a bone; an `elevation` section plane is a world z, a `front` section plane a world x, and it must lie within 1 mm of the rest bounds of one member (finding `section-cantilever`). The house `hillside-badminton-house` is exempt until its modelling is fixed (request 7 of the ticket) and the scenario demands that it fails the rule.

  THE REFERENCE is python-jsonschema, which states every rule as a draft-07 schema over the list of drawings (`contains` of the required drawing, of the cut shape, of the north arrow, of the level figure) and shares no code with the TypeScript
  implementation, and numpy for the bounds of the cantilever members, computed analytically from the bone chain, the extrusion profile and the box transform where the subject tessellates. The vectors of `🧫️fixtures/🏠️house-drawing-set/🔣️.json` are a complete set and its variants; the eight catalog houses are judged by both.

  @id-vector-verdicts
  @level-quick
  @mode-differential
  Scenario: A drawing set is judged alike by the owned validator and by python-jsonschema
    Given a complete 1:500 set and the variants without a storey plan, a section, a cut shape, a north arrow, a name, levels, a site plan, an elevation and with German levels in decimal points
    When the owned validator and python-jsonschema list the drawings each lacks
    Then both lists equal the one the vector states and every finding has a path, a rule key and a message in English and German

  @id-catalog-houses
  @level-quick
  @mode-differential
  Scenario: The eight catalog houses satisfy ruling 13
    Given the houses of the catalog
    When the owned validator and python-jsonschema list the 1:500 drawings each lacks
    Then no house lacks any drawing

  @id-cantilever-sections
  @level-quick
  @mode-differential
  Scenario: The section plane runs through a cantilever member
    Given the houses of the catalog with their cantilever members and the 1:500 sections
    When the owned validator tessellates the members and numpy computes their bounds from the asset, and every plane is also shifted by 100 m
    Then both agree on the members, on which sections run through one, that no shifted section does and that only the exempt house fails the rule

  @id-annotation-vocabulary
  @level-quick
  @mode-differential
  Scenario: The site plan annotations are those of the schema
    Given the complete site plan of the fixture
    When the annotations it carries are read
    Then they are name, north-arrow and levels, as the schema states

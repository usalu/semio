@capability-presentation-1-mutate
@oracle-presentation-1-python-independent
@comparison-ordered-json-v1
@mutations-presentation-1-any
Feature: Apply every typed animate PRESENTATION mutation to the real committed figure deck and against an independent Python implementation
  Both implementations read the committed deck, including its source, frame and fifteen tiles.
  The Python reference parses the deck independently and applies each of the eight mutation kinds.
  Their complete semantic projections are compared, and each inverse restores the base projection.

  @id-mutate
  @level-exhaustive
  @mode-differential
  Scenario Outline: Apply <id> to the real committed deck and observe it move
    Given the real committed deck artifact asset://🎬️demo/🗣️.dsl.semio
    When the <id> mutation is applied through apply_presentation_mutation, and separately by the Python reference
      """
      {"kind": "<id>", "params": <params>}
      """
    Then the resulting projection differs from the base projection in both implementations
    Examples:
      | id                  | params                                                                                                                          |
      | resize-source-frame | {"newFrame":{"x":0.0,"y":0.0,"width":1.0,"height":1.0}}                                                                         |
      | replace-source      | {"newSource":{"src":"/fixture-deck.png","kind":"figure","frame":{"x":0.0,"y":0.0,"width":1.0,"height":1.0},"sourceAspect":1.5}} |
      | create-tile         | {"index":1,"tile":{"id":"t-macro","name":"Macro","crop":{"x":0.4,"y":0.4,"width":0.2,"height":0.2}}}                            |
      | delete-tile         | {"id":"tile-r0-c0"}                                                                                                                 |
      | delete-tiles        | {"ids":["tile-r0-c1","tile-r0-c2"]}                                                                                                   |
      | rename-tile         | {"id":"tile-r0-c0","newName":"Lead"}                                                                                                |
      | resize-tile-crop    | {"id":"tile-r0-c0","newCrop":{"x":0.3,"y":0.3,"width":0.4,"height":0.4}}                                                            |
      | reorder-tiles       | {"id":"tile-r0-c0","toIndex":2}                                                                                                     |

  @id-inverse
  @level-exhaustive
  @mode-differential
  Scenario Outline: Undoing <id> restores the real committed deck exactly
    Given the real committed deck artifact asset://🎬️demo/🗣️.dsl.semio
    When the <id> mutation is applied through apply_presentation_mutation, and separately by the Python reference
      """
      {"kind": "<id>", "params": <params>}
      """
    And every step of its own computed inverse is applied through apply_presentation_mutation, and separately by the Python reference
    Then the projection equals the base projection again in both implementations
    Examples:
      | id                  | params                                                                                                                          |
      | resize-source-frame | {"newFrame":{"x":0.0,"y":0.0,"width":1.0,"height":1.0}}                                                                         |
      | replace-source      | {"newSource":{"src":"/fixture-deck.png","kind":"figure","frame":{"x":0.0,"y":0.0,"width":1.0,"height":1.0},"sourceAspect":1.5}} |
      | create-tile         | {"index":1,"tile":{"id":"t-macro","name":"Macro","crop":{"x":0.4,"y":0.4,"width":0.2,"height":0.2}}}                            |
      | delete-tile         | {"id":"tile-r0-c0"}                                                                                                                 |
      | delete-tiles        | {"ids":["tile-r0-c1","tile-r0-c2"]}                                                                                                   |
      | rename-tile         | {"id":"tile-r0-c0","newName":"Lead"}                                                                                                |
      | resize-tile-crop    | {"id":"tile-r0-c0","newCrop":{"x":0.3,"y":0.3,"width":0.4,"height":0.4}}                                                            |
      | reorder-tiles       | {"id":"tile-r0-c0","toIndex":2}                                                                                                     |

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Decode and re-encode the real committed deck artifact
    Given the real committed deck artifact asset://🎬️demo/🗣️.dsl.semio
    When it is parsed with parse_dsl and printed back with print_dsl
    Then the printed bytes are identical to the committed bytes and reparsing preserves the projection
      """
      {"kind": "identity-round-trip", "params": {"carrier": "byte-exact"}}
      """

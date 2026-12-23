@capability-rewriting-1-mutate
@oracle-rewriting-python-independent
@comparison-ordered-json-v1
@mutations-rewriting-1-any
Feature: Apply every typed graph-rewrite-rule mutation twice — once in Rust, once in Python — and require the same answer

  This case is a cross-language differential. The independent `🐍️.py` oracle reads the
  declared four-member typed rule: workingGraph, rule, parameterBindings and ruleLayout.
  Its workingGraph retains the complete Jack parent and an explicitly declared Semio graph child;
  the child is a separate input with the exact s.stdio.semio/v1/graph dialect. The rule is one graph whose
  nodes and edges carry a role, with a condition, assignments, parameters and a strategy. Geometry keeps binary64 words, and intrinsic
  child properties keep all nine variants, ordered member occurrences and numeric lexemes.

  The document and all twenty mutation payloads use their closed schemas. The Python oracle
  imports no Rust implementation. Strict third-party Ajv schema checks and independent BunSQLite
  child round trips run in the registered Source laws. These scenarios additionally compare actual
  Rust and Python mutation results, declared before/after owners and exact inverse restoration.

  🏗️ **The artifact is real, and it is now the whole building.**
  `shared://♻️mutate-rewrite-1/🔣️.snapshot.json` carries a before-fixture of 180 real pieces, 364
  real ports and 179 real connections in its explicitly declared full Semio child —
  derived ONCE by `🐍️derive-rewriting-fixture.py` in the ticket folder from the real committed IFC 4
  file `../../../🗄️stdio/🗿️artifacts/🏗️ifc/🧫️fixtures/🏗️nakagin-capsule-tower.ifc`, read with
  **IfcOpenShell 0.8.4**. That is the SAME real data the two-piece rule already carried, continued
  rather than replaced: the committed ground-floor document's node ids ARE that file's real
  `ComposePieceAttributes.composeGuid` values, its port ids ARE its real
  `ComposeConnector.composeConnectorId` values, and the derived graph's FIRST edge reproduces the
  committed one address for address. Each node carries its real `composeGuid`, its real name, its
  real placement translation in metres as `properties.position` and that translation's real `z` as
  `properties.tier`; each port carries its real connector id and a direction read off the real
  connection graph (`out` where the file uses it as an `IfcRelConnectsPorts` `RelatingPort`, `in`
  where it uses it as the `RelatedPort`, `inOut` for the six the file connects in neither
  direction); each edge carries the real `ComposeConnectionParams` `rotation`/`shift` the file
  records for the connected capsule.

  TWO values are not in the IFC and are carried from the committed document itself rather than
  invented, which is stated here rather than left to be discovered: a node's editor box
  `width`/`height` (96×48 for the root piece, 88×40 for a capsule — the committed document's own two
  values for exactly those two roles) and the `camera`. Everything else is real IFC data.

  `shared://♻️mutate-rewrite-1/🏢️nakagin-ground-floor/🔣️.snapshot.json` — the two-node rule this case used to rest on,
  derived ONCE by
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️23/END-TO-END-TESTING-REFACTOR/w16-cross-language/🐍️derive-rewrite-rule.py`
  from the artifact's own committed demo document — is NOT gone: `identity-round-trip` still reads it
  beside the whole building and still holds it to its own shape, and additionally requires the two to
  name the same root piece, so a derivation that had drifted off the real model would be red.

  Every scenario declares both parent and child inputs. Whole working-graph replacement also
  declares its replacement child. No handler discovers a sibling input, reconstructs a reduced
  node/edge carrier or parses structured rule meaning from JSON strings. Relative working-graph
  edits are child-lane leaves of the shared Semio graph vocabulary (design §20.15), owned by its
  own cases, never a rewriting parent leaf.

  The committed specification vectors were KEPT, not replaced: `spec-vector-<kind>` replays each
  handcrafted `(before, mutation, after)` triple through both implementations. Unlike this plugin's
  `🔌️jack` sibling, all twenty of them are ACCEPTING, so the accepting direction here already had
  committed evidence; what the real-document rows add is the same twenty verbs against a rule whose
  before-fixture is a real graph rather than a two-node sketch.

  Both implementations assert that each verb writes exactly the semantic members it declares (`delete-rule-node` and
  `rename-rule-variable` write both the rule and its layout).
  The working-graph replacement includes the retained full child in that comparison. Inverse application
  must restore the complete original parent and child, including identifiers, manifests, camera,
  dimensions, endpoint components and intrinsic occurrences.

  @id-mutate
  @level-exhaustive
  @mode-differential
  Scenario Outline: Apply <id> to the real derived Nakagin Capsule Tower rule
    Given the real derived rule shared://♻️mutate-rewrite-1/🔣️.snapshot.json
    And the real derived child shared://♻️mutate-rewrite-1/🪆️content/🔣️.snapshot.json
    And the replacement working child shared://♻️mutate-rewrite-1/🔁️core-only/🪆️content/🔣️.snapshot.json
    When the <id> mutation is applied with the parameters the feature states
      """
      <mutation>
      """
    Then both implementations produce the same rule, and only the members this verb writes moved
    Examples:
      | id | mutation |
      | edit-working-graph | {"mutation":"editWorkingGraph","newWorkingGraph":{"schema":"trinity.graph","name":"Nakagin Capsule Tower — Core Only","manifestId":"nakagin","camera":{"x":{"bits":"0000000000000000"},"y":{"bits":"0000000000000000"},"zoom":{"bits":"3ff0000000000000"}},"content":{"childId":"nakagin-core-only-content","target":{"artifactId":"nakagin-core-only-content","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"graph"}}},"rootNodeId":"","query":""}} |
      | create-rule-node | {"mutation":"createRuleNode","node":{"var":"c","kind":"Piece","role":"create","ensure":false,"ports":[]}} |
      | change-rule-node | {"mutation":"changeRuleNode","node":{"var":"b","kind":"Capsule","role":"preserve","ensure":false,"ports":[]}} |
      | delete-rule-node | {"mutation":"deleteRuleNode","var":"b"} |
      | create-rule-edge | {"mutation":"createRuleEdge","edge":{"var":"s","kind":"Connection","role":"create","ensure":false,"directed":true,"source":{"node":"a"},"target":{"node":"b"}}} |
      | change-rule-edge | {"mutation":"changeRuleEdge","edge":{"var":"r","kind":"Connection","role":"preserve","ensure":false,"directed":false,"source":{"node":"a"},"target":{"node":"b"}}} |
      | delete-rule-edge | {"mutation":"deleteRuleEdge","var":"r"} |
      | rename-rule-variable | {"mutation":"renameRuleVariable","from":"a","to":"core"} |
      | edit-condition | {"mutation":"editCondition","newCondition":"a.tier = 0"} |
      | set-assignment | {"mutation":"setAssignment","assignment":{"var":"b","property":"tier","expression":"$label"}} |
      | remove-assignment | {"mutation":"removeAssignment","var":"a","property":"label"} |
      | set-parameter-spec | {"mutation":"setParameterSpec","parameter":{"name":"tier","kind":"number","default":{"kind":"number","value":{"bits":"3ff0000000000000"}}}} |
      | remove-parameter-spec | {"mutation":"removeParameterSpec","name":"label"} |
      | change-strategy | {"mutation":"changeStrategy","newStrategy":{"mode":"exhaustive","dangling":"refuse","injective":false,"limits":{"steps":8,"elements":64,"matches":16}}} |
      | change-parameter-binding | {"mutation":"changeParameterBinding","key":"label","newValue":{"kind":"string","value":"nakagin-core-rev-b"}} |
      | remove-parameter-binding | {"mutation":"removeParameterBinding","key":"label"} |
      | change-rule-layout-point | {"mutation":"changeRuleLayoutPoint","key":"b","newPoint":{"x":{"bits":"c058200000000000"},"y":{"bits":"405c100000000000"}}} |
      | remove-rule-layout-point | {"mutation":"removeRuleLayoutPoint","key":"a"} |
      | drag-rule-nodes | {"mutation":"dragRuleNodes","targets":["a","b"],"dx":{"bits":"403e000000000000"},"dy":{"bits":"c034000000000000"}} |
      | set-rule-layout-points | {"mutation":"setRuleLayoutPoints","points":[{"key":"b","x":{"bits":"402f000000000000"},"y":{"bits":"c010000000000000"}}],"cleared":["a"]} |

  @id-inverse
  @level-exhaustive
  @mode-differential
  Scenario Outline: Undo <id> on the real derived rule and land back on it
    Given the real derived rule shared://♻️mutate-rewrite-1/🔣️.snapshot.json
    And the real derived child shared://♻️mutate-rewrite-1/🪆️content/🔣️.snapshot.json
    And the replacement working child shared://♻️mutate-rewrite-1/🔁️core-only/🪆️content/🔣️.snapshot.json
    When the <id> mutation is applied and then its own computed inverse is applied
      """
      <mutation>
      """
    Then both implementations agree on the mutated rule AND on the restored one, member for member
    Examples:
      | id | mutation |
      | edit-working-graph | {"mutation":"editWorkingGraph","newWorkingGraph":{"schema":"trinity.graph","name":"Nakagin Capsule Tower — Core Only","manifestId":"nakagin","camera":{"x":{"bits":"0000000000000000"},"y":{"bits":"0000000000000000"},"zoom":{"bits":"3ff0000000000000"}},"content":{"childId":"nakagin-core-only-content","target":{"artifactId":"nakagin-core-only-content","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"graph"}}},"rootNodeId":"","query":""}} |
      | create-rule-node | {"mutation":"createRuleNode","node":{"var":"c","kind":"Piece","role":"create","ensure":false,"ports":[]}} |
      | change-rule-node | {"mutation":"changeRuleNode","node":{"var":"b","kind":"Capsule","role":"preserve","ensure":false,"ports":[]}} |
      | delete-rule-node | {"mutation":"deleteRuleNode","var":"b"} |
      | create-rule-edge | {"mutation":"createRuleEdge","edge":{"var":"s","kind":"Connection","role":"create","ensure":false,"directed":true,"source":{"node":"a"},"target":{"node":"b"}}} |
      | change-rule-edge | {"mutation":"changeRuleEdge","edge":{"var":"r","kind":"Connection","role":"preserve","ensure":false,"directed":false,"source":{"node":"a"},"target":{"node":"b"}}} |
      | delete-rule-edge | {"mutation":"deleteRuleEdge","var":"r"} |
      | rename-rule-variable | {"mutation":"renameRuleVariable","from":"a","to":"core"} |
      | edit-condition | {"mutation":"editCondition","newCondition":"a.tier = 0"} |
      | set-assignment | {"mutation":"setAssignment","assignment":{"var":"b","property":"tier","expression":"$label"}} |
      | remove-assignment | {"mutation":"removeAssignment","var":"a","property":"label"} |
      | set-parameter-spec | {"mutation":"setParameterSpec","parameter":{"name":"tier","kind":"number","default":{"kind":"number","value":{"bits":"3ff0000000000000"}}}} |
      | remove-parameter-spec | {"mutation":"removeParameterSpec","name":"label"} |
      | change-strategy | {"mutation":"changeStrategy","newStrategy":{"mode":"exhaustive","dangling":"refuse","injective":false,"limits":{"steps":8,"elements":64,"matches":16}}} |
      | change-parameter-binding | {"mutation":"changeParameterBinding","key":"label","newValue":{"kind":"string","value":"nakagin-core-rev-b"}} |
      | remove-parameter-binding | {"mutation":"removeParameterBinding","key":"label"} |
      | change-rule-layout-point | {"mutation":"changeRuleLayoutPoint","key":"b","newPoint":{"x":{"bits":"c058200000000000"},"y":{"bits":"405c100000000000"}}} |
      | remove-rule-layout-point | {"mutation":"removeRuleLayoutPoint","key":"a"} |
      | drag-rule-nodes | {"mutation":"dragRuleNodes","targets":["a","b"],"dx":{"bits":"403e000000000000"},"dy":{"bits":"c034000000000000"}} |
      | set-rule-layout-points | {"mutation":"setRuleLayoutPoints","points":[{"key":"b","x":{"bits":"402f000000000000"},"y":{"bits":"c010000000000000"}}],"cleared":["a"]} |

  @id-spec-vector
  @level-exhaustive
  @mode-differential
  Scenario Outline: Replay the committed <id> specification vector through both implementations
    Given the committed before-rule shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/⬅️before/🔣️.json
    And the committed before-child shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/⬅️before/🪆️child/🔣️.json
    And the committed mutation shared://🧬️mutations/<dir>/<fixture>/🦠️mutation/🔣️.json
    And the committed after-rule shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/➡️after/🔣️.json
    And the committed after-child shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/➡️after/🪆️child/🔣️.json
    And the committed diff shared://🧬️mutations/<dir>/<fixture>/🔺️diff/🔣️.json
    And the committed outcome shared://🧬️mutations/<dir>/<fixture>/🎯️outcome/🔣️.json
    When the committed mutation is applied to the committed before-rule
    Then each implementation lands on the committed after-rule, only the members this verb writes moved, and the two agree
    Examples:
      | id | dir | fixture |
      | edit-working-graph | 🖼️edit-working-graph | 🕸️swaps |
      | create-rule-node | 🟢️create-rule-node | ➕️adds |
      | change-rule-node | 🔵️change-rule-node | 🔧️retypes |
      | delete-rule-node | 🔴️delete-rule-node | ✂️cascades |
      | create-rule-edge | 🔗️create-rule-edge | ➕️joins |
      | change-rule-edge | 🪢️change-rule-edge | ↔️undirects |
      | delete-rule-edge | ✂️delete-rule-edge | ✂️cuts |
      | rename-rule-variable | 🏷️rename-rule-variable | 🔁️renames |
      | edit-condition | ❓️edit-condition | ✏️narrows |
      | set-assignment | 📝️set-assignment | ➕️ranks |
      | remove-assignment | 🧽️remove-assignment | ➖️unlabels |
      | set-parameter-spec | 🎛️set-parameter-spec | ➕️declares |
      | remove-parameter-spec | 🗜️remove-parameter-spec | ➖️retires |
      | change-strategy | ♟️change-strategy | 🔁️exhausts |
      | change-parameter-binding | 🔧️change-parameter-binding | 🏷️retitles |
      | remove-parameter-binding | 🧹️remove-parameter-binding | ✂️drops |
      | change-rule-layout-point | 📐️change-rule-layout-point | 📍️nudges |
      | remove-rule-layout-point | 🗑️remove-rule-layout-point | 📐️clears |
      | drag-rule-nodes | 🫳️drag-rule-nodes | 🫳️moves |
      | set-rule-layout-points | 📍️set-rule-layout-points | 📍️places |

  @id-refusals
  @level-exhaustive
  @mode-differential
  Scenario: Refuse every committed refusal by name and leave the rule untouched
    Given the committed refusals shared://🧬️mutations/🚫️refusals/🔣️.json
    And the committed child shared://🧬️mutations/🟢️create-rule-node/➕️adds/📸️snapshot/⬅️before/🪆️child/🔣️.json
    When each committed mutation is applied to the committed before-rule
    Then both implementations report the same status and code

  @id-commuting
  @level-exhaustive
  @mode-differential
  Scenario: Apply edits of different elements in either order
    Given the committed commuting pairs shared://🧬️mutations/🔀️commuting/🔣️.json
    And the committed child shared://🧬️mutations/🟢️create-rule-node/➕️adds/📸️snapshot/⬅️before/🪆️child/🔣️.json
    When each pair is applied in both orders
    Then both orders and both implementations reach the same document

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Read both real derived rules in both languages, and hold the committed carrier to its own law in Rust
    Given the real derived rule shared://♻️mutate-rewrite-1/🔣️.snapshot.json
    And the real derived child shared://♻️mutate-rewrite-1/🪆️content/🔣️.snapshot.json
    And the two-node ground-floor rule this case used to rest on shared://♻️mutate-rewrite-1/🏢️nakagin-ground-floor/🔣️.snapshot.json
    And the two-node ground-floor child shared://♻️mutate-rewrite-1/🏢️nakagin-ground-floor/🪆️content/🔣️.snapshot.json
    And the artifact's own committed carrier asset://🎬️demo/🗣️.dsl.semio
    When each implementation reads both derived rules, and the Rust additionally parses the committed carrier, prints it back and parses it again
    Then both languages read the same four members of each rule, and the Rust reproduces the committed carrier byte for byte

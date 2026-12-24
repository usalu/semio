@capability-cad-1-mutate
@oracle-cad-python-independent
@comparison-ordered-json-v1
@mutations-cad-1-any
Feature: Apply every typed cad composition mutation twice — once in Rust, once in Python — and require the same answer
  This case is a CROSS-LANGUAGE DIFFERENTIAL. The reference is `🐍️.py` in this directory: a
  second implementation of the `s.cad.cad` document and all twenty-one typed mutations, written in Python
  from `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json`, from rules 1, 2 and 7 of
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`, and
  from the committed quintets of all twenty-one kinds — applied, no-op and rejected. It imports nothing from this repository's Rust.

  Why a second implementation rather than a third-party library, and why the previous answer was only
  half right. This case used to argue two things: that the child-slot lifecycle "IS this subset's
  specification, not a fact an external library could confirm or refute", and that registering a
  general-purpose CAD or JSON-patch crate "would put a library that has never seen this document model
  in the position of the reference, which is worse than recording no oracle at all". The second half
  is correct and still stands. The first half was refuted in this same wave by `mutate-gismap-1`,
  which took a Python second implementation over this same carrier: a second implementation written
  from this subset's own schemas is neither a third-party library nor no reference at all.

  What the document is, and why it is unusual: it holds no geometry. Its whole content is HANDLES to
  other documents — four fixed child slots (`shapeModel`, `buildingModel`, `energyModel`,
  `structureClassicModel`), one child collection (`drawings`) — plus a flat node tree and reference
  lists filed per model-definition id. The reference therefore has to implement the child-target wire
  spelling in both directions: the mutation payloads carry a target as the single string
  `"<artifactId>!<artifactKind>@<standard>/<subset>"` while the snapshot carries it EXPANDED into a
  record, so a reader that never split it could not reproduce a single `create-` vector.

  ✅️ ALL TWENTY-ONE KINDS ARE ADJUDICATED AND NONE IS REFUSED. Every child id in this vocabulary is
  supplied by the caller: `create-shape-model` names `shape-model-2` outright and REHANDLES the
  occupied slot. That is the difference between this case and `🧩️mutate-block-3d-1` or
  `🟩️mutate-program-1`, where the corresponding verbs rewrite a child id that is a CONTENT ADDRESS of
  the child document and no specification states the addressing function. Here nothing is
  content-addressed, so nothing has to be guessed — and the inverse of a rehandle is another rehandle
  carrying the displaced handle, which is only expressible for the same reason.

  📌️ TWO CEILINGS ON WHAT THIS COMPARISON ESTABLISHES, stated rather than implied. First, the
  SUBJECT half does not run this subset's codec: `🦀️.rs` beside this file links no plugin
  crate and replays the committed vectors, so today the comparison establishes that an independent
  implementation of the specification computes the committed after-snapshots — a real check of the
  vectors, and the class of check that found `🦅️mutate-jack-1`'s wrong vector — but not yet our codec
  against a second producer. A `cad_mutation_report_json` bridge beside the mutation enum closes it;
  it was not added here for two reasons, and neither is that
  the verb is hard: it is PRODUCTION code in a crate this test-side pass deliberately does not
  touch, and it could not be verified end to end today anyway.
  `parity` was not measured for any case in this pass: the single-case probe
  `parity exhaustive --owner 🗒️note --case mutate-note-1` was killed at the runner's OWN 900 s
  per-case budget while still COMPILING the generated subject host — the runner's message names the
  cause, shared cargo target-dir lock contention from a concurrent session — and then threw
  `spawnSync cargo ETIMEDOUT` out of `runProbe` with no summary line at all.
  `📓️w14-final-audit.md` §5.3 measured the underlying blocker one day earlier (`unresolved import
  component::component_persistent_local` in `semio-plugin`, which sits in every generated
  host's dependency graph); this pass did NOT re-verify whether that is still the state, and says so
  rather than repeating it as fact. This subset's own plugin crate compiles clean at
  `cargo check --lib`. Second, this case reads no real-world
  artifact: all 52 of its vectors (twenty-one applied, fifteen no-op, sixteen rejected) are handcrafted specification vectors.

  The committed specification vectors were KEPT, not replaced, and the reference asserts more against
  them than the subject half can: it applies each verb, requires the committed after-snapshot member
  by member, applies its OWN computed inverse and requires the committed before-snapshot back — the
  full inverse law, where the subject half asserts only the weaker footprint precondition.

  @id-mutate
  @level-exhaustive
  @mode-differential
  Scenario Outline: The committed <id> vector declares its own kind and moves the document
    Given the committed specification vector for the <id> kind
      """
      {
        "kind": "<id>",
        "before": "shared://🧬️mutations/<vector>/📸️snapshot/⬅️before/🔣️.json",
        "mutation": "shared://🧬️mutations/<vector>/🦠️mutation/🔣️.json",
        "diff": "shared://🧬️mutations/<vector>/🔺️diff/🔣️.json",
        "outcome": "shared://🧬️mutations/<vector>/🎯️outcome/🔣️.json",
        "after": "shared://🧬️mutations/<vector>/📸️snapshot/➡️after/🔣️.json"
      }
      """
    Then the committed mutation payload declares the <id> kind
    And the after-snapshot differs from the before-snapshot, or the committed outcome declares the vector a no-op
    Examples:
      | id                             | vector                                                                                 |
      | create-shape-model             | 🧱create-shape-model/🧱️rehandles                          |
      | delete-shape-model             | 🧨delete-shape-model/🕳️vacates-the-shape-slot                                     |
      | create-building-model          | 🏢create-building-model/🏢️rehandles                    |
      | delete-building-model          | 💥delete-building-model/🏚️vacates                               |
      | create-energy-model            | ⚡create-energy-model/⚡️rehandles                        |
      | delete-energy-model            | 🔌delete-energy-model/🔌️vacates                                   |
      | create-structure-classic-model | 🏛️create-structure-classic-model/🏛️rehandles  |
      | delete-structure-classic-model | 💣delete-structure-classic-model/🏚️vacates             |
      | create-drawing                 | 📐️create-drawing/📐️appends-drawing-2                                             |
      | delete-drawing                 | 🧹delete-drawing/🚫️removes-drawing-1                                              |
      | create-brep                    | 🧊️create-brep/🧊️inserts-topology-at-middle |
      | delete-brep                    | 🧹delete-brep/🧹️removes-middle-topology |
      | create-node                    | ➕create-node/🌱️appends-node-3                                                    |
      | delete-node                    | 🗑️delete-node/🚫️removes-node-2                                                    |
      | rename-node                    | 🏷️rename-node/🔤️relabels-the-root-node                                            |
      | change-reference-hidden        | 👁️change-reference-hidden/🙈️hides                             |
      | change-reference-locked        | 🔒change-reference-locked/🔓️unlocks                           |
      | change-reference-width         | 📏change-reference-width/↔️widens                       |
      | move-reference                 | 📍move-reference/📍️moves                           |
      | replace-reference-media        | 🖇️replace-reference-media/🖼️reattaches          |
      | replace-references             | 📎replace-references/🔄️swaps                             |
      | create-annotation              | 🗒️create-annotation/🌱️appends                                                    |
      | replace-annotation             | 🖍️replace-annotation/✏️relabels                                                  |
      | delete-annotation              | 🚮delete-annotation/🚮️removes-first                                               |
      | create-construction-plane      | 🛬create-construction-plane/🌱️appends                                             |
      | delete-construction-plane      | 🛫delete-construction-plane/🛫️removes                                             |
      | create-layer                   | ➕create-layer/🌱️inserts                                                            |
      | delete-layer                   | 🗑️delete-layer/🚫️removes                                                           |
      | rename-layer                   | 🏷️rename-layer/🔤️renames                                                           |
      | reorder-layer                  | 🔀️reorder-layer/🔝️raises                                                           |
      | change-layer-hidden            | 👁️change-layer-hidden/🙈️hides                                                      |
      | change-layer-locked            | 🔒change-layer-locked/🔒️locks                                                       |
      | change-layer-color             | 🎨️change-layer-color/🎨️paints                                                      |
      | change-layer-material          | 🧱️change-layer-material/🧱️assigns                                                  |

  @id-inverse
  @level-exhaustive
  @mode-differential
  Scenario Outline: The committed <id> vector changes only what its diff declares
    Given the committed specification vector for the <id> kind
      """
      {
        "kind": "<id>",
        "before": "shared://🧬️mutations/<vector>/📸️snapshot/⬅️before/🔣️.json",
        "mutation": "shared://🧬️mutations/<vector>/🦠️mutation/🔣️.json",
        "diff": "shared://🧬️mutations/<vector>/🔺️diff/🔣️.json",
        "outcome": "shared://🧬️mutations/<vector>/🎯️outcome/🔣️.json",
        "after": "shared://🧬️mutations/<vector>/📸️snapshot/➡️after/🔣️.json"
      }
      """
    Then every field where the after-snapshot differs from the before-snapshot is declared by the committed diff
    And every field the committed diff declares actually differs
    Examples:
      | id                             | vector                                                                                 |
      | create-shape-model             | 🧱create-shape-model/🧱️rehandles                          |
      | delete-shape-model             | 🧨delete-shape-model/🕳️vacates-the-shape-slot                                     |
      | create-building-model          | 🏢create-building-model/🏢️rehandles                    |
      | delete-building-model          | 💥delete-building-model/🏚️vacates                               |
      | create-energy-model            | ⚡create-energy-model/⚡️rehandles                        |
      | delete-energy-model            | 🔌delete-energy-model/🔌️vacates                                   |
      | create-structure-classic-model | 🏛️create-structure-classic-model/🏛️rehandles  |
      | delete-structure-classic-model | 💣delete-structure-classic-model/🏚️vacates             |
      | create-drawing                 | 📐️create-drawing/📐️appends-drawing-2                                             |
      | delete-drawing                 | 🧹delete-drawing/🚫️removes-drawing-1                                              |
      | create-brep                    | 🧊️create-brep/🧊️inserts-topology-at-middle |
      | delete-brep                    | 🧹delete-brep/🧹️removes-middle-topology |
      | create-node                    | ➕create-node/🌱️appends-node-3                                                    |
      | delete-node                    | 🗑️delete-node/🚫️removes-node-2                                                    |
      | rename-node                    | 🏷️rename-node/🔤️relabels-the-root-node                                            |
      | change-reference-hidden        | 👁️change-reference-hidden/🙈️hides                             |
      | change-reference-locked        | 🔒change-reference-locked/🔓️unlocks                           |
      | change-reference-width         | 📏change-reference-width/↔️widens                       |
      | move-reference                 | 📍move-reference/📍️moves                           |
      | replace-reference-media        | 🖇️replace-reference-media/🖼️reattaches          |
      | replace-references             | 📎replace-references/🔄️swaps                             |
      | create-annotation              | 🗒️create-annotation/🌱️appends                                                    |
      | replace-annotation             | 🖍️replace-annotation/✏️relabels                                                  |
      | delete-annotation              | 🚮delete-annotation/🚮️removes-first                                               |
      | create-construction-plane      | 🛬create-construction-plane/🌱️appends                                             |
      | delete-construction-plane      | 🛫delete-construction-plane/🛫️removes                                             |
      | create-layer                   | ➕create-layer/🌱️inserts                                                            |
      | delete-layer                   | 🗑️delete-layer/🚫️removes                                                           |
      | rename-layer                   | 🏷️rename-layer/🔤️renames                                                           |
      | reorder-layer                  | 🔀️reorder-layer/🔝️raises                                                           |
      | change-layer-hidden            | 👁️change-layer-hidden/🙈️hides                                                      |
      | change-layer-locked            | 🔒change-layer-locked/🔒️locks                                                       |
      | change-layer-color             | 🎨️change-layer-color/🎨️paints                                                      |
      | change-layer-material          | 🧱️change-layer-material/🧱️assigns                                                  |

  @id-outcome
  @level-exhaustive
  @mode-differential
  Scenario Outline: The committed <kind> vector declares the <status> outcome and leaves the document exactly as it was
    Given the committed specification vector for the <kind> kind and its <status> outcome
      """
      {
        "kind": "<kind>",
        "status": "<status>",
        "before": "shared://🧬️mutations/<vector>/📸️snapshot/⬅️before/🔣️.json",
        "mutation": "shared://🧬️mutations/<vector>/🦠️mutation/🔣️.json",
        "outcome": "shared://🧬️mutations/<vector>/🎯️outcome/🔣️.json",
        "after": "shared://🧬️mutations/<vector>/📸️snapshot/➡️after/🔣️.json"
      }
      """
    Then the committed mutation payload declares the <kind> kind
    And the committed outcome declares the <status> status, with its code and path when it is a refusal
    And the after-snapshot equals the before-snapshot
    Examples:
      | id | kind | status | vector |
      | create-shape-model-no-op | create-shape-model | no-op | 🧱create-shape-model/🔁️warns |
      | create-shape-model-rejected | create-shape-model | rejected | 🧱create-shape-model/🚫️refuses |
      | delete-shape-model-no-op | delete-shape-model | no-op | 🧨delete-shape-model/🔁️warns |
      | create-building-model-no-op | create-building-model | no-op | 🏢create-building-model/🔁️warns |
      | create-building-model-rejected | create-building-model | rejected | 🏢create-building-model/🚫️refuses |
      | delete-building-model-no-op | delete-building-model | no-op | 💥delete-building-model/🔁️warns |
      | create-energy-model-no-op | create-energy-model | no-op | ⚡create-energy-model/🔁️warns |
      | create-energy-model-rejected | create-energy-model | rejected | ⚡create-energy-model/🚫️refuses |
      | delete-energy-model-no-op | delete-energy-model | no-op | 🔌delete-energy-model/🔁️warns |
      | create-structure-classic-model-no-op | create-structure-classic-model | no-op | 🏛️create-structure-classic-model/🔁️warns |
      | create-structure-classic-model-rejected | create-structure-classic-model | rejected | 🏛️create-structure-classic-model/🚫️refuses |
      | delete-structure-classic-model-no-op | delete-structure-classic-model | no-op | 💣delete-structure-classic-model/🔁️warns |
      | create-drawing-rejected | create-drawing | rejected | 📐️create-drawing/🚫️refuses |
      | delete-drawing-rejected | delete-drawing | rejected | 🧹delete-drawing/🚫️refuses |
      | create-brep-rejected | create-brep | rejected | 🧊️create-brep/🚫️refuses |
      | delete-brep-rejected | delete-brep | rejected | 🧹delete-brep/🚫️refuses |
      | create-node-rejected | create-node | rejected | ➕create-node/🚫️refuses |
      | delete-node-rejected | delete-node | rejected | 🗑️delete-node/🚫️refuses |
      | rename-node-no-op | rename-node | no-op | 🏷️rename-node/🔁️warns |
      | rename-node-rejected | rename-node | rejected | 🏷️rename-node/🚫️refuses |
      | change-reference-hidden-no-op | change-reference-hidden | no-op | 👁️change-reference-hidden/🔁️warns |
      | change-reference-hidden-rejected | change-reference-hidden | rejected | 👁️change-reference-hidden/🚫️refuses |
      | change-reference-locked-no-op | change-reference-locked | no-op | 🔒change-reference-locked/🔁️warns |
      | change-reference-locked-rejected | change-reference-locked | rejected | 🔒change-reference-locked/🚫️refuses |
      | change-reference-width-no-op | change-reference-width | no-op | 📏change-reference-width/🔁️warns |
      | change-reference-width-rejected | change-reference-width | rejected | 📏change-reference-width/🚫️refuses |
      | move-reference-no-op | move-reference | no-op | 📍move-reference/🔁️warns |
      | move-reference-rejected | move-reference | rejected | 📍move-reference/🚫️refuses |
      | replace-reference-media-no-op | replace-reference-media | no-op | 🖇️replace-reference-media/🔁️warns |
      | replace-reference-media-rejected | replace-reference-media | rejected | 🖇️replace-reference-media/🚫️refuses |
      | replace-references-no-op | replace-references | no-op | 📎replace-references/🔁️warns |
      | create-annotation-rejected | create-annotation | rejected | 🗒️create-annotation/🚫️refuses |
      | replace-annotation-rejected | replace-annotation | rejected | 🖍️replace-annotation/🚫️refuses |
      | delete-annotation-rejected | delete-annotation | rejected | 🚮delete-annotation/🚫️refuses |
      | create-construction-plane-rejected | create-construction-plane | rejected | 🛬create-construction-plane/🚫️refuses |
      | delete-construction-plane-rejected | delete-construction-plane | rejected | 🛫delete-construction-plane/🚫️refuses |
      | replace-annotation-no-op | replace-annotation | no-op | 🖍️replace-annotation/🔁️warns |
      | create-layer-rejected | create-layer | rejected | ➕create-layer/🚫️refuses |
      | delete-layer-rejected | delete-layer | rejected | 🗑️delete-layer/🚫️refuses |
      | rename-layer-no-op | rename-layer | no-op | 🏷️rename-layer/🔁️warns |
      | rename-layer-rejected | rename-layer | rejected | 🏷️rename-layer/🚫️refuses |
      | reorder-layer-no-op | reorder-layer | no-op | 🔀️reorder-layer/🔁️warns |
      | reorder-layer-rejected | reorder-layer | rejected | 🔀️reorder-layer/🚫️refuses |
      | change-layer-hidden-no-op | change-layer-hidden | no-op | 👁️change-layer-hidden/🔁️warns |
      | change-layer-hidden-rejected | change-layer-hidden | rejected | 👁️change-layer-hidden/🚫️refuses |
      | change-layer-locked-no-op | change-layer-locked | no-op | 🔒change-layer-locked/🔁️warns |
      | change-layer-locked-rejected | change-layer-locked | rejected | 🔒change-layer-locked/🚫️refuses |
      | change-layer-color-no-op | change-layer-color | no-op | 🎨️change-layer-color/🔁️warns |
      | change-layer-color-rejected | change-layer-color | rejected | 🎨️change-layer-color/🚫️refuses |
      | change-layer-material-no-op | change-layer-material | no-op | 🧱️change-layer-material/🔁️warns |
      | change-layer-material-rejected | change-layer-material | rejected | 🧱️change-layer-material/🚫️refuses |

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Decode and re-encode the reference-bearing CAD composition
    Given the committed before-snapshot shared://🧬️mutations/📎replace-references/🔄️swaps/📸️snapshot/⬅️before/🔣️.json
    When it is parsed by the platform's own dependency-free JSON reader, re-serialized and parsed again
    Then the document is unchanged and the re-serialized bytes are not the committed bytes

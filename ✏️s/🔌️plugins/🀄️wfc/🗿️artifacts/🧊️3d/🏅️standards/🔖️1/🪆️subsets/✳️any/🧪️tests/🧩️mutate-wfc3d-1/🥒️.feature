@capability-wfc3d-1-mutate
@oracle-wfc3d-python-independent
@comparison-ordered-json-v1
@mutations-wfc3d-1-any
Feature: Apply every typed wfc3d mutation twice — once in Rust, once in Python — and require the same answer
  This case is a CROSS-LANGUAGE DIFFERENTIAL. The reference is `🐍️.py` in this directory: a second
  implementation of the `s.wfc.wfc3d` document and all twenty-two typed mutations, written in Python from
  `../../🧬️schema/📸️snapshot/🔣️.json`, `../../🧬️schema/🧬️mutations/🔣️.json` and each
  `../../🧬️schema/🧬️mutations/<kind>/🧬️schema/🔣️.json`, plus the committed quintets. It
  imports nothing from this repository's Rust, so a bug that lives in the Rust diff builder cannot
  also live in the reference.

  Why a second implementation rather than a third-party library. This document is the INPUT to a
  wave-function-collapse solve, not its output. A WFC library computes a collapse; none of them
  carries the problem statement as a document and none of them reads this carrier, so none can answer
  what `delete-tile` does to a rule set or where `create-slot` inserts. The SOLVE itself is
  deliberately out of scope here: it is an inference, pinned by this artifact's own deterministic-seed
  and contradiction tests and by the committed example outcomes, not by this editing algebra.

  Four facts only the committed vectors state, and both implementations take them from there. The
  payload is EXTERNALLY tagged — `{"DeleteSlot": {…}}`, a PascalCase variant name as the single key.
  A `create-*` carries the collection's CANONICAL SORTED insertion index, which is what makes a delete
  followed by its inverse restore the row's position rather than append it. There are TWO cascades and
  they are asymmetric: `delete-slot` drops every edge incident to the slot and says so with an
  `info`-level `mutation.cascade`, while `delete-tile` drops every rule NAMING the tile AND
  releases every pin ON it and narrows every slot restriction listing it, under `mutation.cascade`. And a refusal produces an EMPTY
  delta with a diagnostic rather than an error, so applying a refused mutation is a document no-op —
  which is why the reference asserts the outcome's messages, not an error type.

  📌️ ONE CEILING ON WHAT THIS ESTABLISHES, stated rather than implied. The reference replays the
  committed vectors and computes its own answer for each; it does not drive this subset's Rust codec.
  What it establishes is that an independent implementation of the specification computes the same
  deltas, the same after-snapshots, the same diagnostics AND the same inverses — a real check of the
  vectors and of the algebra, but not yet our codec against a second producer.

  @id-mutate
  @level-exhaustive
  @mode-differential
  Scenario Outline: The committed <id> vector declares its own kind and moves the document
    Given the committed specification vector for the <kind> kind
      """
      {
        "kind": "<kind>",
        "before": "shared://🧬️mutations/<vector>/📸️snapshot/⬅️before/🔣️.json",
        "mutation": "shared://🧬️mutations/<vector>/🦠️mutation/🔣️.json",
        "diff": "shared://🧬️mutations/<vector>/🔺️diff/🔣️.json",
        "outcome": "shared://🧬️mutations/<vector>/🎯️outcome/🔣️.json",
        "after": "shared://🧬️mutations/<vector>/📸️snapshot/➡️after/🔣️.json"
      }
      """
    Then the committed mutation payload declares the <kind> kind
    And the after-snapshot differs from the before-snapshot, or the committed outcome declares the vector a no-op
    Examples:
      | id | kind | vector |
      | change-seed | change-seed | 🎲️change-seed/🎲️reseeds |
      | change-solver | change-solver | ⚙️change-solver/⚙️retunes |
      | drag-slots | drag-slots | ✋️drag-slots/✋️lifts-both-rooms-two-storeys |
      | skips-a-slot-the-corridor-lacks | drag-slots | ✋️drag-slots/⚠️skips |
      | set-slot-positions | set-slot-positions | 🎯️set-slot-positions/🎯️sets |
      | create-slot | create-slot | 🧩️create-slot/🧩️inserts |
      | delete-slot | delete-slot | 🕳️delete-slot/🕳️removes |
      | move-slot | move-slot | 🚚️move-slot/🚚️lifts-room-b-one-storey |
      | resize-slot | resize-slot | 📐️resize-slot/📐️widens |
      | connect-slots | connect-slots | 🔗️connect-slots/🔗️joins |
      | disconnect-slots | disconnect-slots | ✂️disconnect-slots/✂️severs |
      | pin-slot | pin-slot | 📌️pin-slot/📌️pins-room-a-to-the-room-tile |
      | unpin-slot | unpin-slot | 📍️unpin-slot/📍️releases-the-pin-on-room-a |
      | restrict-slot | restrict-slot | 🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile |
      | set-slot-pins | set-slot-pins | 🧷️set-slot-pins/🧷️pins-the-whole-solution |
      | set-slot-restrictions | set-slot-restrictions | 🧱️set-slot-restrictions/🧱️restricts-both-rooms |
      | replace-content | replace-content | 🔁️replace-content/🔁️loads-another-document |
      | create-tile | create-tile | 🀄️create-tile/🀄️adds |
      | delete-tile | delete-tile | 🗑️delete-tile/🗑️drops |
      | change-tile-weight | change-tile-weight | ⚖️change-tile-weight/⚖️raises |
      | change-tile-media | change-tile-media | 🖼️change-tile-media/🖼️swaps |
      | create-rule | create-rule | 🚦️create-rule/🚦️forbids |
      | delete-rule | delete-rule | 🚫️delete-rule/🚫️drops |
      | change-tile-label | change-tile-label | 🏷️change-tile-label/🏷️relabels |
      | change-rule | change-rule | ⛓️change-rule/⛓️forbids-corridor |
      | change-edge | change-edge | 🔀️change-edge/🔀️rewires |

  @id-inverse
  @level-exhaustive
  @mode-differential
  Scenario Outline: The committed <id> vector changes only what its diff declares, and inverts exactly
    Given the committed specification vector for the <kind> kind
      """
      {
        "kind": "<kind>",
        "before": "shared://🧬️mutations/<vector>/📸️snapshot/⬅️before/🔣️.json",
        "mutation": "shared://🧬️mutations/<vector>/🦠️mutation/🔣️.json",
        "diff": "shared://🧬️mutations/<vector>/🔺️diff/🔣️.json",
        "outcome": "shared://🧬️mutations/<vector>/🎯️outcome/🔣️.json",
        "after": "shared://🧬️mutations/<vector>/📸️snapshot/➡️after/🔣️.json"
      }
      """
    Then every field where the after-snapshot differs from the before-snapshot is declared by the committed diff
    And every field the committed diff declares actually differs
    And the reference's own inverse of the committed mutation restores the before-snapshot exactly
    Examples:
      | id | kind | vector |
      | change-seed | change-seed | 🎲️change-seed/🎲️reseeds |
      | change-solver | change-solver | ⚙️change-solver/⚙️retunes |
      | drag-slots | drag-slots | ✋️drag-slots/✋️lifts-both-rooms-two-storeys |
      | skips-a-slot-the-corridor-lacks | drag-slots | ✋️drag-slots/⚠️skips |
      | set-slot-positions | set-slot-positions | 🎯️set-slot-positions/🎯️sets |
      | create-slot | create-slot | 🧩️create-slot/🧩️inserts |
      | delete-slot | delete-slot | 🕳️delete-slot/🕳️removes |
      | move-slot | move-slot | 🚚️move-slot/🚚️lifts-room-b-one-storey |
      | resize-slot | resize-slot | 📐️resize-slot/📐️widens |
      | connect-slots | connect-slots | 🔗️connect-slots/🔗️joins |
      | disconnect-slots | disconnect-slots | ✂️disconnect-slots/✂️severs |
      | pin-slot | pin-slot | 📌️pin-slot/📌️pins-room-a-to-the-room-tile |
      | unpin-slot | unpin-slot | 📍️unpin-slot/📍️releases-the-pin-on-room-a |
      | restrict-slot | restrict-slot | 🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile |
      | set-slot-pins | set-slot-pins | 🧷️set-slot-pins/🧷️pins-the-whole-solution |
      | set-slot-restrictions | set-slot-restrictions | 🧱️set-slot-restrictions/🧱️restricts-both-rooms |
      | replace-content | replace-content | 🔁️replace-content/🔁️loads-another-document |
      | create-tile | create-tile | 🀄️create-tile/🀄️adds |
      | delete-tile | delete-tile | 🗑️delete-tile/🗑️drops |
      | change-tile-weight | change-tile-weight | ⚖️change-tile-weight/⚖️raises |
      | change-tile-media | change-tile-media | 🖼️change-tile-media/🖼️swaps |
      | create-rule | create-rule | 🚦️create-rule/🚦️forbids |
      | delete-rule | delete-rule | 🚫️delete-rule/🚫️drops |
      | change-tile-label | change-tile-label | 🏷️change-tile-label/🏷️relabels |
      | change-rule | change-rule | ⛓️change-rule/⛓️forbids-corridor |
      | change-edge | change-edge | 🔀️change-edge/🔀️rewires |

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Decode and re-encode the three-slot corridor problem
    Given the committed before-snapshot shared://🧬️mutations/🎲️change-seed/🎲️reseeds/📸️snapshot/⬅️before/🔣️.json
    When it is parsed by the platform's own dependency-free JSON reader, re-serialized and parsed again
    Then the document is unchanged and every tile keeps its inline mesh buffers

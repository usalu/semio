@capability-vdi3805-1-mutate
@oracle-vdi3805-1-python-independent
@comparison-ordered-json-v1
@mutations-vdi3805-1-any
Feature: Apply every typed VDI 3805 mutation against an independent Python implementation
  `s.norm-product-data.vdi3805` is a semio-NATIVE artifact and no third party reads or writes it, so the second producer a
  differential comparison needs is a second IMPLEMENTATION: the shared norm reference engine
  (`✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py`), which `🐍️.py` beside this file feeds with this subset's
  kind list, vectors and carrier. It is written from the repository's own specification of what a semantic
  mutation means (the verb table, the `new<Field>` naming mechanic, the addressing convention and the derivation
  rules) and imports nothing from the Rust it judges.

  Both implementations read the SAME committed bytes: every `(before, mutation, after, outcome)` path below is a
  declared `shared://` fixture, so neither side holds a transcription that could drift. The 22 `✅apply` vectors
  cover every kind of the current vocabulary (11 `change`, 5 `remove`, 4 `add`, 1 `rename`, 1 `resize`) on a VDI 3805 manufacturer product data file; each vector's after-snapshot and
  diff were written by production dispatch and its mutation is the canonical Rust wire. Each side asserts the same
  laws in role — the applied document must BE the committed after-snapshot, an `applied` vector must move the
  document, and the mutation followed by its OWN computed inverse must restore the before-snapshot exactly, list
  position included. `parity` adds that two implementations, in two languages, reach the same document.

  `inverse-` projects BOTH the mutated and the restored document, so the mutated half distinguishes the rows.

  ⚠️ Honest boundary — the CARRIER. `identity-round-trip` reads the committed
  `asset://🎬️demo/🗣️.dsl.semio`. The carrier has no published grammar: the committed
  `📖️component.grammar.semio` is the repository-wide `payload = OCTET+` placeholder, so the two sides are compared
  at the envelope preamble, the ordered lines and the digest and length of what each re-emitted.

  @id-mutate
  @level-exhaustive
  @mode-differential
  Scenario Outline: Apply <id> to its committed specification vector
    Given the committed before-snapshot shared://🧬️mutations/<dir>/<fixture>/🔣️.before.json
    And the committed mutation payload shared://🧬️mutations/<dir>/<fixture>/🔣️.mutation.json
    And the committed after-snapshot shared://🧬️mutations/<dir>/<fixture>/🔣️.after.json
    And the committed outcome shared://🧬️mutations/<dir>/<fixture>/🔣️.outcome.json
    When both implementations apply the committed mutation to the committed before-snapshot
    Then each reaches the committed after-snapshot under the committed outcome status and the two agree
    Examples:
      | id                           | dir                            | fixture |
      | change-manufacturer-file     | 🏭️change-manufacturer-file     | ✅apply  |
      | change-limits                | 🚧️change-limits                | ✅apply  |
      | change-correction-as-of      | 📅️change-correction-as-of      | ✅apply  |
      | change-strict-mode           | 🔒️change-strict-mode           | ✅apply  |
      | change-edition-profile       | 🔖️change-edition-profile       | ✅apply  |
      | remove-edition-profile       | 🧹️remove-edition-profile       | ✅apply  |
      | add-product                  | 📦️add-product                  | ✅apply  |
      | remove-product               | 🗑️remove-product               | ✅apply  |
      | rename-product               | 🏷️rename-product               | ✅apply  |
      | change-product-configuration | 🎛️change-product-configuration | ✅apply  |
      | change-product-records       | 🧾️change-product-records       | ✅apply  |
      | add-geometry                 | 🧊️add-geometry                 | ✅apply  |
      | remove-geometry              | 🚮️remove-geometry              | ✅apply  |
      | resize-geometry              | 📐️resize-geometry              | ✅apply  |
      | add-geometry-connection      | 🔌️add-geometry-connection      | ✅apply  |
      | remove-geometry-connection   | ✂️remove-geometry-connection   | ✅apply  |
      | change-geometry-parameters   | 🧮️change-geometry-parameters   | ✅apply  |
      | add-curve                    | 📈️add-curve                    | ✅apply  |
      | remove-curve                 | 📉️remove-curve                 | ✅apply  |
      | change-curve-points          | 📍️change-curve-points          | ✅apply  |
      | change-catalog-extensions    | 🧩️change-catalog-extensions    | ✅apply  |
      | change-record-extensions     | 🪪️change-record-extensions     | ✅apply  |
      | change-stated-zero           | 0️⃣️change-stated-zero           | ✅apply  |
      | remove-stated-zero           | 🕳️remove-stated-zero           | ✅apply  |
      | remove-geometry-connection-middle | ✂️remove-geometry-connection   | 🧭️middle |
      | remove-product-middle        | 🗑️remove-product               | 🧭️middle |
      | change-product-configuration-synced | 🎛️change-product-configuration | 🔗️synced |
      | change-product-configuration-without-record | 🎛️change-product-configuration | 📭️without-record |
      | change-product-configuration-stated-zero | 🎛️change-product-configuration | 0️⃣️stated-zero |
      | remove-product-stated-zero | 🗑️remove-product | 0️⃣️stated-zero |
      | remove-curve-stated-zero | 📉️remove-curve | 0️⃣️stated-zero |
      | change-curve-points-stated-zero | 📍️change-curve-points | 0️⃣️stated-zero |
      | change-product-configuration-respelled | 🎛️change-product-configuration | 🪞️respelled |

  @id-inverse
  @level-exhaustive
  @mode-differential
  Scenario Outline: Undoing <id> restores its committed before-snapshot
    Given the committed before-snapshot shared://🧬️mutations/<dir>/<fixture>/🔣️.before.json
    And the committed mutation payload shared://🧬️mutations/<dir>/<fixture>/🔣️.mutation.json
    And the committed after-snapshot shared://🧬️mutations/<dir>/<fixture>/🔣️.after.json
    And the committed outcome shared://🧬️mutations/<dir>/<fixture>/🔣️.outcome.json
    When each implementation applies the committed mutation and then its OWN computed inverse
    Then both restore the before-snapshot and agree on the mutated and the restored document
    Examples:
      | id                           | dir                            | fixture |
      | change-manufacturer-file     | 🏭️change-manufacturer-file     | ✅apply  |
      | change-limits                | 🚧️change-limits                | ✅apply  |
      | change-correction-as-of      | 📅️change-correction-as-of      | ✅apply  |
      | change-strict-mode           | 🔒️change-strict-mode           | ✅apply  |
      | change-edition-profile       | 🔖️change-edition-profile       | ✅apply  |
      | remove-edition-profile       | 🧹️remove-edition-profile       | ✅apply  |
      | add-product                  | 📦️add-product                  | ✅apply  |
      | remove-product               | 🗑️remove-product               | ✅apply  |
      | rename-product               | 🏷️rename-product               | ✅apply  |
      | change-product-configuration | 🎛️change-product-configuration | ✅apply  |
      | change-product-records       | 🧾️change-product-records       | ✅apply  |
      | add-geometry                 | 🧊️add-geometry                 | ✅apply  |
      | remove-geometry              | 🚮️remove-geometry              | ✅apply  |
      | resize-geometry              | 📐️resize-geometry              | ✅apply  |
      | add-geometry-connection      | 🔌️add-geometry-connection      | ✅apply  |
      | remove-geometry-connection   | ✂️remove-geometry-connection   | ✅apply  |
      | change-geometry-parameters   | 🧮️change-geometry-parameters   | ✅apply  |
      | add-curve                    | 📈️add-curve                    | ✅apply  |
      | remove-curve                 | 📉️remove-curve                 | ✅apply  |
      | change-curve-points          | 📍️change-curve-points          | ✅apply  |
      | change-catalog-extensions    | 🧩️change-catalog-extensions    | ✅apply  |
      | change-record-extensions     | 🪪️change-record-extensions     | ✅apply  |
      | change-stated-zero           | 0️⃣️change-stated-zero           | ✅apply  |
      | remove-stated-zero           | 🕳️remove-stated-zero           | ✅apply  |

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Re-emit the real committed VDI 3805 document from the parsed carrier
    Given the real committed text artifact asset://🎬️demo/🗣️.dsl.semio
    When each implementation parses the artifact and prints it back to its canonical carrier bytes
    Then both reproduce the committed file byte for byte and agree on the parsed fields and the digest of what they emitted

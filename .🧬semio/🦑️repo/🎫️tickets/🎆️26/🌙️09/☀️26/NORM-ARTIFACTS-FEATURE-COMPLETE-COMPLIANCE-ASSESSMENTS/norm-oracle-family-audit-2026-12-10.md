# Norm Oracle Family Audit

The independent harness executed 5,798 mutation and inverse handlers across 15 norm families. It compared each non-EN1997 handler against the original shared-engine behavior on the same fixtures; all 33 failures below were identical before and after the EN1997 normalization and companion-mapping change. EN1997 passed all 432 handlers. Carrier identity tests and Rust subject builds were not run.

The first line records the independent oracle's refusal or expected-output disagreement; it does not by itself assign fault to the oracle or subject.

- `🔩️en1993 / mutate-insert-joint-action`: mutate-insert-joint-action: the applied document does not match the committed after-snapshot
- `🔩️en1993 / inverse-remove-joint-action`: inverse-remove-joint-action: an inverse step was refused: insert-joint-action inserts id 'joint-w1', which this collection already holds
- `🔩️en1993 / mutate-insert-fatigue-band`: mutate-insert-fatigue-band: the committed vector declares this mutation applied, yet this implementation refused it: insert-fatigue-band addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-fatigue-band`: inverse-insert-fatigue-band: the forward mutation could not be applied to its own committed before-snapshot: insert-fatigue-band addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-fatigue-band`: mutate-remove-fatigue-band: the committed vector declares this mutation applied, yet this implementation refused it: remove-fatigue-band addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-fatigue-band`: inverse-remove-fatigue-band: the forward mutation could not be applied to its own committed before-snapshot: remove-fatigue-band addresses a collection this document does not carry
- `🔩️en1993 / mutate-insert-cf-action`: mutate-insert-cf-action: the committed vector declares this mutation applied, yet this implementation refused it: insert-cf-action addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-cf-action`: inverse-insert-cf-action: the forward mutation could not be applied to its own committed before-snapshot: insert-cf-action addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-cf-action`: mutate-remove-cf-action: the committed vector declares this mutation applied, yet this implementation refused it: remove-cf-action addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-cf-action`: inverse-remove-cf-action: the forward mutation could not be applied to its own committed before-snapshot: remove-cf-action addresses a collection this document does not carry
- `🔩️en1993 / mutate-insert-plated-action`: mutate-insert-plated-action: the committed vector declares this mutation applied, yet this implementation refused it: insert-plated-action addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-plated-action`: inverse-insert-plated-action: the forward mutation could not be applied to its own committed before-snapshot: insert-plated-action addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-plated-action`: mutate-remove-plated-action: the committed vector declares this mutation applied, yet this implementation refused it: remove-plated-action addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-plated-action`: inverse-remove-plated-action: the forward mutation could not be applied to its own committed before-snapshot: remove-plated-action addresses a collection this document does not carry
- `🔩️en1993 / mutate-insert-tension-action`: mutate-insert-tension-action: the committed vector declares this mutation applied, yet this implementation refused it: insert-tension-action addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-tension-action`: inverse-insert-tension-action: the forward mutation could not be applied to its own committed before-snapshot: insert-tension-action addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-tension-action`: mutate-remove-tension-action: the committed vector declares this mutation applied, yet this implementation refused it: remove-tension-action addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-tension-action`: inverse-remove-tension-action: the forward mutation could not be applied to its own committed before-snapshot: remove-tension-action addresses a collection this document does not carry
- `🔩️en1993 / mutate-insert-tower-action`: mutate-insert-tower-action: the committed vector declares this mutation applied, yet this implementation refused it: insert-tower-action addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-tower-action`: inverse-insert-tower-action: the forward mutation could not be applied to its own committed before-snapshot: insert-tower-action addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-tower-action`: mutate-remove-tower-action: the committed vector declares this mutation applied, yet this implementation refused it: remove-tower-action addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-tower-action`: inverse-remove-tower-action: the forward mutation could not be applied to its own committed before-snapshot: remove-tower-action addresses a collection this document does not carry
- `🔩️en1993 / mutate-insert-pile-action`: mutate-insert-pile-action: the applied document does not match the committed after-snapshot
- `🔩️en1993 / inverse-remove-pile-action`: inverse-remove-pile-action: this kind changes the document, so its computed inverse must not be empty
- `🔩️en1993 / mutate-insert-crane-action`: mutate-insert-crane-action: the committed vector declares this mutation applied, yet this implementation refused it: insert-crane-action addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-crane-action`: inverse-insert-crane-action: the forward mutation could not be applied to its own committed before-snapshot: insert-crane-action addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-crane-action`: mutate-remove-crane-action: the committed vector declares this mutation applied, yet this implementation refused it: remove-crane-action addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-crane-action`: inverse-remove-crane-action: the forward mutation could not be applied to its own committed before-snapshot: remove-crane-action addresses a collection this document does not carry
- `🔩️en1993 / mutate-insert-frame-member-basis`: mutate-insert-frame-member-basis: the committed vector declares this mutation applied, yet this implementation refused it: insert-frame-member-basis addresses None, which is not an ordered collection
- `🔩️en1993 / inverse-insert-frame-member-basis`: inverse-insert-frame-member-basis: the forward mutation could not be applied to its own committed before-snapshot: insert-frame-member-basis addresses None, which is not an ordered collection
- `🔩️en1993 / mutate-remove-frame-member-basis`: mutate-remove-frame-member-basis: the committed vector declares this mutation applied, yet this implementation refused it: remove-frame-member-basis addresses a collection this document does not carry
- `🔩️en1993 / inverse-remove-frame-member-basis`: inverse-remove-frame-member-basis: the forward mutation could not be applied to its own committed before-snapshot: remove-frame-member-basis addresses a collection this document does not carry
- `🧩️en1994 / mutate-change-beam-steel-designation`: mutate-change-beam-steel-designation: the applied document does not match the committed after-snapshot

The 32 EN1993 failures shared one oracle-contract cause: 18 insert/remove taxonomy entries had `edit: null` even though the production `EDIT_RULES` table declares their actual collection paths and selectors. Synchronizing those 18 entries from that table made all 1,420 EN1993 oracle handlers pass; no production result or expected vector was changed.

The EN1994 steel-designation failure was an oracle wiring defect: production replaces a recognized section using `SteelSection::from_catalogue`, while the existing Python section-catalogue loader was never registered. The adapter now registers that loader for EN1994 and other families clear it. All 263 EN1994 oracle handlers pass. This uses the production catalogue as common input and is not an independent numerical check of its section dimensions.

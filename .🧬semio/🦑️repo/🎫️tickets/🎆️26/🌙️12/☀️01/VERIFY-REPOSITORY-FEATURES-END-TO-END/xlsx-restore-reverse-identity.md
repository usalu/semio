# XLSX Shared Restore Reverse Identity

## Borrowed reverse identity check

The ticket draft checks whether an XML diff leaves its borrowed source document unchanged. It uses the XML validator first, compares changed document fields exactly and uses the existing sparse child-origin lookup for splices. A modification-only patch on the original child slice checks only the addressed children. A splice can require scanning the compared children but builds no replacement tree. Header attributes are compared in order, and equal replacement nodes are accepted even when they are owned by the diff.

Eight language-neutral cases passed against the extracted production XML validator and materializer and the independent jsdom reference. They cover equivalent replacements, changed payload, removal and reinsertion, equal and unequal shifted children, exact and reordered attributes, and duplicate removal refusal. The isolated Rust harness uses simplified XML model and boundary types. It runs the current child, attribute and node routines. This draft is not yet a production XLSX reverse check and does not establish OPC equality, history authority, physical funding or cancellation.

## Composed anchor and redo evidence

Four additional neutral scenarios passed against the actual extracted XML composer, validator and materializer and the jsdom reference. They exercise an inserted anchor with a narrow implicit successor attribute change, an inserted row and shifted follower, exact attribute-order differences on an unrelated successor, and a redo that is invalid against the restored intermediate tree. The check validates redo before composing because composition can mask an invalid intermediate edit. For the later XLSX integration, both envelopes must be constrained to one existing worksheet document with no OPC, part-list or content-type effects. An unchanged composed XML tree alone is not proof of those envelope properties.

## Production integration

The XLSX restore planner now checks the forward and redo envelopes before comparing their composition with the original worksheet. Each envelope must contain one existing worksheet document patch. OPC edits, content-type edits and insertion, removal or movement of XML parts cause refusal. The planner validates redo against the staged intermediate worksheet first and checks the original package authority after the exact comparison succeeds.

The authoritative product XML module now implements the exact comparison. The Rust extraction harness ran all 12 neutral fixtures with that module and the live validator, materializer and composer. The jsdom reference independently passed the same 12 fixtures. The focused XML source limit check passed. The XLSX source limit check found no over-limit target. Base mutations measured 3,999 of 4,000 active lines and base inferences measured 3,910 of 4,000. The harness does not compile the complete XLSX dependency graph or exercise Store history, so native and browser verification remain pending.

The extraction harness also exercised 11 package envelope cases using the live guard with minimal package structs. One document edit was admitted. It refused absent or multiple edits, a different part, OPC changes, removal, insertion, movement, a content-type change and a missing document patch. All 23 Rust cases passed. The independent jsdom reference covers the 12 XML identity cases.

## Empty child replacement validation

The low-level materializer retains a child when a replacement has an absent node. The public validator refuses that payload before either materialization or sparse comparison runs. The dedicated child-coordinate cursor requires the removed collection for deletion. Two fixtures cover refusal both with and without a concurrent splice. All 25 extracted Rust cases and all 14 jsdom XML cases passed. No product change was required for this edge case.

The 25-case extraction harness now runs the live XLSX worksheet round-trip function in the four composed cases. It includes the actual XML `ColdMutationDiff::absorb` implementation, the exact identity comparison and both envelope checks. The positive cases also assert that a refused package authority still prevents acceptance. Package and authority structures in the extraction harness are minimal doubles. All cases passed and jsdom independently agreed on the 14 XML results.

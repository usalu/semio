# File data behind `debug_assert` (audit points checked in source)

Patch `file-data-checks.patch`: base live + wave4, applies without fuzz, no file shared with the round-2 set. **Not compiled or run.**
"Linked" = in the Cargo manifest closure (normal, non-optional dependencies) of the PDF 1.7 editor and the note components; it does not say the code is called there.

| # | Verdict | Linked PDF / note | Fix and law |
|---|---|---|---|
| 1a `from_preflighted_array` | all callers check the length first (the two puzzle wasm envelopes). Left as is | yes / yes (only puzzle calls it) | none |
| 1b `admit_preflighted_page` | real: `construct_and_admit_artifact_envelope_ingress_page` preflights the **declared** length, the producer builds the page afterwards | yes / yes (only puzzle calls it) | the ingress uses `admit_into`, refusing with `artifact-envelope.ingress-page`; both unchecked admit functions removed. Law on the page owner, not on the ingress |
| 2 brep tolerances | real for `+inf` (`-inf` and NaN already fell back to the default) | no / no | `body_from_snapshot` refuses non-finite tolerances with `KernelError::InvalidInput` (now NaN and `-inf` too) |
| 3 all-zero xoshiro | real | no / no | `restore` refuses with `SamplingError::Corrupted` |
| 4 newline in a printed atom | real only through edge labels: `print_fused_edge_arrow` writes `label.id`/`kind` unquoted; other text is bare-checked or escaped | yes / yes | `Writer::atom` writes `\n`/`\r` escaped, so the line structure holds. Printing has no error channel; I expect the reader to refuse such an atom, not tested. A space in an edge label can still split it: not covered by this patch |
| 5 `from_raw_parts(storage, self.length)` | dropped: `length` is set only at construction to the copied byte count, never written again (same in `fixed-replay-seed`) | yes / yes (seed page: note only) | none |

## Split (the combined patch is renamed `file-data-checks.superseded`)

- `file-data-checks-1b.patch` (page owner, store page wrapper, ingress; the removal needs all three) and `file-data-checks-2-3.patch`: **Note's round-2 set already contains both** (item 9 of its README; the seven files are byte-identical to wave4 plus these). Apply them only if that set does not land.
- `edge-labels.patch` (replaces the point-4 row above; base live + wave4, no file shared with the set; not compiled or run).

### Point 4: the reader and the fix
- The fused form `-id:kind>` is one lexer token of identifier characters without `-`. It takes **no quotes and no escapes**; a space, `-`, newline or bracket breaks it into other tokens.
- The bracket form `-[id:kind]->` already exists in the grammar, but all three readers took identifiers only there.
- So: the readers (notation, native decoding, record wire) now also accept quoted text in brackets, and the writers (notation `print_edge`, both paths of the record encoder) use that form exactly when `fused_label` says the label is not one token. Fused labels print byte for byte as before, except those starting with `inf`, which the lexer can take as a number and now go in brackets.
- Such labels can be created: the binary record decoder accepts any string for them.
- `Writer::atom` is unchanged: no file text reaches it with a newline once labels are quoted, so its assertion guards only code.
- Law `every_edge_label_round_trips_through_the_grammar`: all C0 controls, DEL, NEL, U+2028, umlauts, emoji, quotes, backslash, space and structural characters, as id, kind and both, directed and not, through `print_edge` and `parse_edge_text`. **Not covered by a law:** the record encoder's two paths and the other two readers.

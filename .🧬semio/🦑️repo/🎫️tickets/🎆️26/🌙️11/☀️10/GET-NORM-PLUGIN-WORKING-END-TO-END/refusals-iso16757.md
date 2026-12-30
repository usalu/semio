# ISO 16757: texts and input paths behind the seven `{err}` places (23 December)

Paths are below `🧬️schema`. Lines as in live now; the places lie below `💡️inferences/⚖️checks`. No rule was added to the shared table and no place was changed for this list.

**State:** the seven places were already rewritten in live before the request to wait arrived. They no longer use `{err}`: each error is typed and gives its cause in both languages through `words()`. The texts below are the ones in the code. `code` is a proposal; it does not exist in the code. The folder does not need the shared `Refusal`.

## The seven places

| No | Reported line | Line now | Row | Subject of the row |
|---|---|---|---|---|
| 1 | `📈️part1/🎯️selection-and-bim-checks:327` | `📈️part1/🎯️selection-and-bim-checks:328` | `iso16757.1.10.bim.{index}` | `catalogue.productIndexes[id={index}]` |
| 2 | `📐️part2:153` | `📐️part2:153` | `iso16757.2.6.2.substitute.{id}` | `geometry.objects.{id}.parameterBindings` |
| 3 | `📐️part2:357` | `📐️part2:357` | `iso16757.2.7.1.bbox.{id}` | `geometry.objects.{id}.shape` |
| 4 | `🔄️part5:41` | `🔄️part5:48` | `iso16757.5.geometry.occurrences.{id}` | `geometry.objects.{id}.shape` |
| 5 | `🔄️part5:392` | gone | `iso16757.5.6.10.partNumber` (remedy) | the remedy now depends on the error, see `part_number_remedies` |
| 6 | `🔄️part5:433` | `🔄️part5:461` | `iso16757.5.6.10.partNumber` | `partNumberRule` |
| 7 | `🔄️part5:698` | `🔄️part5:730` | `iso16757.5.8.scriptSafety` | `partNumberRule.source` |

The cause is a part of the sentence of its row, so it has no capital letter and no full stop. Example: "Part number calculation failed: division by zero."

The files of the texts:

| Short name | File below `🧬️schema` |
|---|---|
| `part-5-exchange` | `📸️snapshot/🔄️part-5-exchange/🦀️.rs` |
| `part-2-geometry` | `📸️snapshot/📐️part-2-geometry/🦀️.rs` |
| `solid-volume` | `📸️snapshot/📐️part-2-geometry/🧊️solid-volume/🦀️.rs` |
| `🧩️parts` | `💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🦀️.rs` |

## Part number (places 6 and 7)

| Text at | code | fields | EN | DE |
|---|---|---|---|---|
| `part-5-exchange:98` | `script.division-by-zero` | `partNumberRule.source` | division by zero | Division durch null |
| `part-5-exchange:99` | `script.not-a-calculation` | `partNumberRule.source` (also for a name without an entry in `partNumberInputs`) | '{expression}' is neither a number, an input nor a calculation | '{expression}' ist weder Zahl noch Eingabe noch Rechnung |
| `part-5-exchange:97` | `script.refused-call` | `partNumberRule.source` (place 6 only; the safety row fails before with a text of its own) | a file, network or import call | ein Datei-, Netz- oder Importaufruf |
| `part-5-exchange:95` | `script.step-limit` | `scriptLimits.maxSteps` | more steps than the limit of {limit} | mehr Schritte als die Grenze von {limit} |
| `part-5-exchange:94` | `script.recursion-limit` | `scriptLimits.maxRecursion` | nested deeper than the limit of {limit} | tiefer verschachtelt als die Grenze von {limit} |
| `part-5-exchange:93` | `script.timeout` | `scriptLimits.timeoutMs` | not finished after {milliseconds} ms | nach {milliseconds} ms nicht fertig |
| `🧩️parts:509` | `table.no-matching-row` | `partNumberRule.rows`, `partNumberInputs` (place 6 only) | no row of the table matches the inputs | keine Zeile der Tabelle passt zu den Eingaben |
| `🧩️parts:508` | `table.missing-output` | `partNumberRule.outputColumn`, `partNumberRule.rows` (place 6 only) | the matching row has no column '{column}' | die passende Zeile hat keine Spalte '{column}' |

## BIM embedding (place 1)

| Text at | code | fields | EN | DE |
|---|---|---|---|---|
| `🧩️parts:140` | `embedding.unknown-variant` | `catalogue.productIndexes[id={index}].variantId` | the product has no variant '{id}' | das Produkt hat keine Variante '{id}' |
| `🧩️parts:141` | `embedding.no-variant` | `catalogue.productIndexes[id={index}].variantId` | no variant is entered | es ist keine Variante eingetragen |
| `🧩️parts:142` | `embedding.outside-domain` | `catalogue.products[id={product}].variants[id={variant}].parameterValues.{id}` | the value of the parameter '{id}' is not one of its allowed values | der Wert des Parameters '{id}' gehört nicht zu seinen zulässigen Werten |

## Shape (places 2 and 3)

| Text at | code | fields | EN | DE |
|---|---|---|---|---|
| `solid-volume:64` | `shape.missing-dimension` | `geometry.objects.{id}.shape` (the primitive can be a child or lie behind a reference; the error does not say which) | the dimension '{dimension}' is missing | die Abmessung '{dimension}' fehlt |
| `solid-volume:66` | `shape.empty-boolean` | `geometry.objects.{id}.shape` (as above) | a boolean node has no children | ein boolescher Knoten hat keine Kinder |
| `solid-volume:67` | `shape.unresolved-reference` | `geometry.objects.{id}.shape` (as above) | a reference leads to no shape | ein Verweis führt zu keiner Form |
| `solid-volume:68` | `shape.reference-cycle` | `geometry.objects.{id}.shape` (as above) | the references form a cycle | die Verweise bilden einen Kreis |

## Occurrence count (place 4)

| Text at | code | fields | EN | DE |
|---|---|---|---|---|
| `part-2-geometry:202` | `occurrences.missing-object` | `geometry.objects.{id}` (`{id}` is the object the reference names) | geometry.objects.{id} does not exist | geometry.objects.{id} gibt es nicht |
| `part-2-geometry:203` | `occurrences.missing-shape` | `geometry.objects.{id}.shape` | geometry.objects.{id}.shape is empty | geometry.objects.{id}.shape ist leer |
| `part-2-geometry:204` | `occurrences.reference-cycle` | `geometry.objects.{id}.shape` | the references of geometry.objects.{id} lead back to it | die Verweise von geometry.objects.{id} führen auf es zurück |

## Texts that do not reach one of the seven places

| Error | EN | DE | Why |
|---|---|---|---|
| `UnknownIndex` | the product index '{id}' does not exist | den Produktindex '{id}' gibt es nicht | the check only asks for indexes of the document |
| `UnknownProduct` | the product '{id}' does not exist | das Produkt '{id}' gibt es nicht | the check leaves such an index out before |
| `UnknownKind` | this application does not compute the primitive | diese Anwendung berechnet das Primitiv nicht | has an open row of its own |
| `OutsideModel` | outside the range of our model | außerhalb des Bereichs unseres Modells | has an open row of its own |
| `WorkLimit` | more nodes than this application counts | mehr Knoten, als diese Anwendung zählt | has an open row of its own |
| `Cancelled` | the count was cancelled | die Zählung wurde abgebrochen | the check never cancels |
| `TooLong` | longer than {bytes} bytes | länger als {bytes} Byte | has an open row of its own |
| `MissingInput` | the input '{input}' is missing | die Eingabe '{input}' fehlt | nothing creates it; an unknown name ends as "not a calculation" |

## If the shared type is wanted here later

- `fields` of `Refusal` are input keys of a catalogue entry with labels. ISO 16757 has no such entries, so the full sentence and the path above would be needed.
- For shapes the error would have to carry the path of the node before a row can point at the exact dimension.

## Changed after this list was written

- The remedy of the part number row (place 5) no longer repeats the cause and no longer offers all three limits. It depends on the typed error; the choices are in the report `norm-iso16757-2026-12-22.md`.

# Learned Cargo target memory reservations

## English

The host capacity gate records successful process-tree memory observations for Cargo `check`, `test`, and `build`. The identity includes the working directory, Cargo profile, package selection, and target selectors such as features, target triple, and test binary. Direct Cargo and nested `repo cargo` invocations are recognized by `repo capacity run`. Opaque shell commands continue to use their declared reservation.

The host-local ledger sits under `disk-reservations/memory-peaks-v1`, beside disk-growth history. Each completed run writes an atomic sample and the ledger retains the newest 24 samples per target. The reservation is their nearest-rank p90 plus the greater of 128 MB and 20% of p90, rounded up. Admission caps learned values at the host budget. Cold targets use the caller's declaration or the authored Cargo policy. Larger observations are charged immediately and request in-place growth through the existing capacity gate.

`repo capacity status` shows the p90, sample count, and learned reservation in English or German. The same fields are available as `memoryPeaks` in JSON.

| Verification | Result |
| --- | --- |
| Schema, fixtures, and independent SQLite oracle | Passed. The memory ledger, disk ledger, and growing-holder suites ran 17 tests. |
| Cargo ingress | Passed. A 700 MB observation produced an 840 MB reservation. A repeat observed 1100 MB and grew in place. The next estimate was 1320 MB, and a failed run left the two samples intact. |
| TypeScript typecheck | Passed for 109 files, including 101 importers. The tool reported three errors outside its checked files. |
| Live macOS probe | Two successful runs of `semio-host-memory-live-probe`, profile `test`, kind `test`, both declaring `--memory=4096`. The first grant reserved 4096 MB. Status then reported one sample at p90 147 MB and a 275 MB reservation. The second grant reserved 275 MB. Status then reported two samples. |
| Rust status reader | The separately compiled reader returned the same target, two samples, 147 MB p90, and 275 MB reservation from the live ledger. |

The broader TypeScript suite reproduced an optional disk-recovery assertion for `cache gc` that expected a decline and received an admission. The Cargo memory test passed in that run and in isolation.

The full native CLI build stopped in the repository MCP build script because the catalogue entries `runs list`, `runs status`, `runs wait`, `runs log`, and `runs kill` were missing from its exposure policy. The end-to-end native CLI status fixtures require that binary.

## Deutsch

Die Kapazitätssteuerung speichert den gemessenen Spitzenverbrauch des Prozessbaums erfolgreicher Cargo-Aufrufe für `check`, `test` und `build`. Zum Schlüssel gehören Arbeitsverzeichnis, Cargo-Profil, Paketauswahl und Zielselektoren wie Features, Zielplattform und Testprogramm. `repo capacity run` erkennt direkte Cargo-Aufrufe sowie verschachtelte Aufrufe von `repo cargo`. Bei undurchsichtigen Shell-Kommandos gilt weiterhin die angegebene Reservierung.

Das hostlokale Ledger liegt unter `disk-reservations/memory-peaks-v1` neben der Historie des Plattenwachstums. Jeder abgeschlossene Lauf schreibt einen atomaren Messdatensatz. Pro Ziel bleiben die 24 jüngsten Messwerte erhalten. Die Reservierung ergibt sich aus dem p90 nach der Nearest-Rank-Methode und dem größeren Puffer aus 128 MB oder aufgerundeten 20 % des p90. Das Hostbudget begrenzt die gelernte Reservierung. Ohne Messhistorie gilt der angegebene Wert oder die Cargo-Richtlinie. Höhere Messwerte werden sofort angerechnet und lösen eine Vergrößerung über die bestehende Kapazitätssteuerung aus.

`repo capacity status` zeigt p90, Anzahl der Messwerte und gelernte Reservierung auf Deutsch oder Englisch. Dieselben Felder stehen im JSON-Abschnitt `memoryPeaks`.

| Prüfung | Ergebnis |
| --- | --- |
| Schema, Testdaten und unabhängiges SQLite-Orakel | Bestanden. Die Tests für Speicherledger, Plattenledger und wachsende Reservierungen umfassten 17 Fälle. |
| Cargo-Aufrufpfad | Bestanden. Aus 700 MB Messwert wurden 840 MB Reservierung. Beim nächsten Lauf wuchs die Reservierung auf die gemessenen 1100 MB. Die nächste Schätzung betrug 1320 MB. Ein fehlgeschlagener Lauf änderte die zwei Messwerte nicht. |
| TypeScript-Typprüfung | Bestanden für 109 Dateien, darunter 101 importierende Dateien. Das Werkzeug meldete drei Fehler außerhalb der geprüften Dateien. |
| Live-Test unter macOS | Zwei erfolgreiche Läufe von `semio-host-memory-live-probe` mit Profil `test`, Art `test` und jeweils `--memory=4096`. Der erste reservierte 4096 MB. Danach meldete der Status einen Messwert mit p90 von 147 MB und 275 MB Reservierung. Der zweite reservierte 275 MB. Danach meldete der Status zwei Messwerte. |
| Rust-Statusleser | Der separat kompilierte Leser lieferte aus dem Live-Ledger dasselbe Ziel, zwei Messwerte, 147 MB p90 und 275 MB Reservierung. |

Im breiteren TypeScript-Testlauf wurde ein Fehler der optionalen Plattenbereinigung für `cache gc` reproduziert. Der Test erwartete eine Ablehnung und erhielt eine Zulassung. Der Cargo-Speichertest war in diesem Lauf und separat erfolgreich.

Der vollständige native CLI-Build brach im MCP-Buildskript ab. Die Katalogeinträge `runs list`, `runs status`, `runs wait`, `runs log` und `runs kill` fehlten in der Freigaberichtlinie. Die Ende-zu-Ende-Tests des nativen CLI-Status benötigen diese Binärdatei.

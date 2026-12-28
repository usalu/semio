# 🧩️ e12 = e11 + Spurregel + Drive-Deckel

Patch `e12-host.patch` (7 Dateien, gegen `src-e11`, mit `patch -p1`; die Pacing-Datei dort hat CRLF, der Patch behält das). Der Umweg von e11 bleibt. Bauen erst nach dem Kernbau, aus der Klon-Quelle selbst, nicht aus einer Kopie.

## Zähler im alten Host

| Zähler | Zählt | Mit kürzeren Kreuzungen |
|---|---|---|
| Commit-Nachlauf, 64 | Drain-Abfragen | löste ~25× früher: **geheilt** (eine leere Abfrage zählt den Anteil ihrer 100-ms-Scheibe) |
| Settle ohne Fortschritt, 128 (wirft „stalled“ bzw. beruhigt) | Fortsetzungen | Deckel gilt erst ab `startJob`; dann wartet der Jobschritt in der Spur und das Settle gibt sie sofort ab |
| Drain-Budget 4096 | Abfragen je Runde | Runden wiederholen sich: ohne Wirkung |
| Befehls-Nachlauf | Fortsetzungen | keine Grenze, solange `more-work`: ohne Wirkung |
| `PLUGIN_UI_CONTINUATION_LIMIT` 4096 (Quittungsschleifen) | Kreuzungen mit Ereignis | nur Quittungen: ohne Wirkung |
| Deckblatt 22 s, `completion-unconfirmed` 30 s, Befehlsstillstand | Zeit | ohne Wirkung |

## Browser-Beweis (e11 und e12 nebeneinander, gleiche Last, abwechselnd)

1. a305s Lauf „10 Formen“, 20 Mal je Stand: jede Form da (Zählung **und** Füllfarbe in der Form), keine Zeile `completion-unconfirmed` / `command stalled` / `refused` / `stalled`; Zeit Loslassen→Zählung und Loslassen→Farbe, Median und 90 %.
2. „Auswählen“, 10 Mal: Klick auf eine Form, Zeit bis Auswahlrahmen; danach Verschieben, das Dokument bewegt sich.
3. Nachlauf-Probe (der Zähler): zeichnen und sofort, ohne Pause, das nächste Werkzeug und die nächste Form, 20 Paare: beide da.
4. Langer Job: während eines Exports weiterzeichnen: nichts geht verloren, keine Meldung.
5. Bestanden, wenn nichts verloren und keine solche Zeile; e12 im Median nicht später als e11.

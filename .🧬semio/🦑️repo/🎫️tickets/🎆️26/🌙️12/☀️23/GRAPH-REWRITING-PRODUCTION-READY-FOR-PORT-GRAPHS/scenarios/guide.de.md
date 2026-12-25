# ♻️ Umschreibeditor: Anleitung

Stand: beschreibt den Editor wie entworfen. Mit † markierte Angaben hängen von Beschriftungen, Tasten oder Verhalten ab, die noch nicht feststehen. Nichts wurde in der laufenden Anwendung ausprobiert.

Eine Regel ist eine Zeichnung aus Knoten, Anschlüssen und Verbindungen. Jedes Element hat eine Rolle, die sagt, was mit ihm geschieht.

## 🖼️ Die Fenster†

| Fenster | Inhalt |
|---|---|
| LHS | was die Regel sucht: behaltene, gelöschte und verbotene Elemente |
| RHS | was danach da ist: behaltene und erzeugte Elemente |
| Vorher | dein Graph mit allen Treffern |
| Nachher | das Ergebnis, Schritt für Schritt |
| Parameter | Strategie, Limits, Parameter |
| Jack† | die Regel als Text |

LHS und RHS sind zwei Sichten auf eine Regel. Wird ein behaltener Knoten verschoben, wandert er in beiden.

## ✏️ Eine Regel zeichnen

1. Knoten hinzufügen: Umschalt+N†, oder eine Art aus dem Katalog ziehen. Oder in „Vorher“ Knoten auswählen und „Regel aus Auswahl erzeugen“ (Umschalt+R†) wählen. Das ersetzt die aktuelle Regel.
2. Die Art im Inspektionsfeld setzen. Leer bedeutet beliebige Art.
3. Anschlüsse mit „Anschluss hinzufügen“ ergänzen. Der Name muss genau dem Anschluss im Graphen entsprechen (auf Puzzle 2D etwa `v0`, `sl0_d0`, `link`).
4. Zwei Anschlüsse durch Ziehen verbinden. „Verbundenen Knoten hinzufügen“ (Umschalt+E†) ergänzt einen Nachbarn.
5. „Gerichtet“ ausschalten, wenn die Verbindung in beide Richtungen laufen darf.

Art, Anschlüsse und Verbindungsart eines behaltenen Elements sind vorher und nachher gleich. Wer sie in RHS ändert, ändert auch, was die Regel sucht.†

## 🎭️ Rollen

Elemente auswählen und das Kontextmenü oder die Tasten† verwenden.

| Rolle | Taste | Markierung | Bedeutung |
|---|---|---|---|
| Behalten | Umschalt+P | durchgezogen, Gleichheitszeichen | muss da sein, bleibt |
| Löschen | Umschalt+D | gestrichelt, Minus | muss da sein, wird entfernt |
| Erzeugen | Umschalt+C | breit, Plus | wird hinzugefügt |
| Verbieten | Umschalt+F | Strichpunkt, Kreuz | darf nicht da sein |

Wird ein behaltenes Element in RHS gelöscht, erhält es die Rolle „Löschen“. Löschen in LHS entfernt es aus der Regel.

Alle verbotenen Elemente bilden zusammen ein Muster†: Die Regel ist nur blockiert, wenn alle gemeinsam vorhanden sind.

Für „dieser Anschluss ist frei“: einen verbotenen Knoten hinzufügen, den Anschluss damit verbinden und „Gerichtet“ ausschalten. Eine Verbindung zu einem anderen Knoten desselben Treffers wird dabei nicht erkannt.

## 🧮️ Bedingungen und neue Werte

Die Bedingung filtert Treffer. Eine Zuweisung setzt eine Eigenschaft eines behaltenen oder erzeugten Elements (`radius=s.radius - 4`).

- Werte mit `variable.eigenschaft` lesen, Parameter mit `$name`.
- `= != < <= > >= in and or not`, `+ - * / %`, Text in `'Anführungszeichen'`.
- `degree(n)` zählt die Verbindungen eines Knotens. Außerdem `min max abs floor ceil round length contains startsWith endsWith coalesce`.
- Eine fehlende Eigenschaft ist `null`. Ein vertippter Name ist daher kein Fehler: Die Bedingung ist einfach nicht wahr, und das Zuweisen von `null` entfernt die Eigenschaft.†
- Alle Werte werden aus dem Graphen vor dem Schritt gelesen.

## 🔍️ Treffer prüfen

„Vorher“ markiert alle Treffer. Mit Alt+Links und Alt+Rechts† durchgehen oder alle zeigen.

Gibt es keinen Treffer, sagt der Editor, warum†: Er nennt den Grund (kein Element dieser Art, Anschluss fehlt, nicht verbunden, zwei Variablen bräuchten dasselbe Element, Bedingung falsch, verbotenes Muster gefunden, Kanten blieben lose), markiert das Regelelement, das er nicht zuordnen konnte, und den Teil des Graphen, den er bereits gefunden hatte.

Das „Warum“ erscheint nur, wenn es gar keinen Treffer gibt, nicht wenn es weniger sind als erwartet.†

## ♟️ Strategie und Limits

| Strategie | Was geschieht |
|---|---|
| Einmal anwenden | der ausgewählte Treffer, sonst der erste |
| Auf alle Treffer zugleich anwenden | so viele Treffer, wie ohne gemeinsame Knoten oder Verbindungen möglich sind, behaltene eingeschlossen |
| Wiederholen, bis kein Treffer bleibt | ein Schritt nach dem anderen |

„Der erste“ richtet sich nach den Ids der Elemente, geordnet nach den Variablennamen der Regel.

Limits: Schritte (1.000), Größe als Knoten plus Verbindungen (16.384), Treffer (4.096). Ein Lauf, der eines erreicht, hält an und behält den letzten gültigen Graphen. Eine wachsende Regel braucht einen Grund zum Aufhören: ein verbotenes Muster oder einen Wert, der in Richtung einer Grenze in der Bedingung schrumpft.

## ⏯️ Schritte verfolgen

„Nachher“ zeigt das Ergebnis, während es berechnet wird. „Vorheriger Schritt“, „Nächster Schritt“ (Alt+Unten, Alt+Oben†) und „Ergebnis zeigen“ blättern. „Vorschau abbrechen“ (Umschalt+X†) stoppt, „Erneut ausführen“ startet neu. Jede Änderung beginnt eine neue Vorschau; die alte ist als „Veraltet“ gekennzeichnet, bis die neue da ist.

Die Zeile über dem Ergebnis nennt das Ende des Laufs: beendet, Schrittlimit, Größenlimit, Trefferlimit, Zyklus, abgebrochen oder abgelehnt.

## ✅️ Anwenden

„Auf Graph anwenden“ (Strg+Eingabe, unter macOS Befehl+Eingabe†) schreibt das gezeigte Ergebnis als eine Änderung in den Arbeitsgraphen. Rückgängig nimmt sie zurück. Bei einem nicht fertig gewordenen Lauf muss „Unfertiges Ergebnis trotzdem anwenden“ bestätigt werden.

## 🧩️ Eine Regel auf ein Puzzle-2D-Dokument anwenden†

1. Den Ausgang „Umschreibregel“ des Umschreibeditors mit dem Eingang „Umschreibregel“ des Puzzle-2D-Dokuments verbinden.
2. Die Regel läuft auf der Fläche und wird sofort angewendet, als eine Änderung, die sich rückgängig machen lässt. Eine Vorschau auf der Fläche gibt es nicht.

Unterschiede zur Vorschau:

- Erzeugte Teile erhalten alle Anschlüsse ihrer Art, nicht nur die gezeichneten. Eine wiederholende Regel kann deshalb auf der Fläche länger laufen als in der Vorschau. Zeichne jeden Anschluss, den ein späterer Schritt braucht.
- Während die Regel läuft, hat ein erzeugtes Teil weder Radius noch Symbol, wenn du sie nicht zuweist.
- Die Knotenart muss schon auf der Fläche oder in ihrem Artenkatalog vorkommen.
- Jeder Anschluss trägt eine Verbindung, und die Anschlussarten müssen zusammenpassen.
- Anschlüsse einer Fläche haben keine Richtung: die Richtung in der Regel offen lassen.
- „Einmal anwenden“ nimmt den ersten Treffer; ein im Editor ausgewählter Treffer wird nicht übergeben.
- Wird ein Lauf nicht fertig oder eine einzelne Änderung abgelehnt (gesperrtes Element, belegter Anschluss, Limit), wird gar nichts geändert.
- Ein erzeugtes Teil ohne zugewiesene Position wird an eine freie Stelle in der Nähe gesetzt.

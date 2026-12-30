---
name: en1990
kind: user
---

# EN 1990 Basis of design

Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility).

## English

### Status

Nothing on this page is verified against the printed standard: all 323 EN 1990 values in the registry are marked unverified. A check that passes or warns and reads such a value ends as "Unverified basis"; a failing check stays failed. A met check on a value that is only in the code (Tables 2.1, B3, B4, B5, D1, the 100 years of a bridge) stays open as well, and so does a met design dimension, because the model does not say which side is unfavourable. Only checks that compare entered values alone can pass, for example the design strength of a material.

### What is covered

- Combinations of actions: Eq. 6.10; 6.10a/6.10b for buildings under the EN annex only (NA-DE and bridges use 6.10). The material norms always use 6.10, which is on the safe side, so under the EN annex their design effect can be larger; every STR and GEO check names its equation. Also 6.11b accidental, 6.12b seismic, 6.14b to 6.16b serviceability; leading and accompanying actions, mutually exclusive groups (group field of a variable action, traffic groups), favourable variables dropped, K_FI on unfavourable actions only. EQU uses set A, STR and GEO use set B, GEO with set C is a separate check.
- Partial and combination factors from Tables A1.1, A2.1 to A2.3 (snow split at 1000 m for both annexes).
- Both senses of an effect: STR, GEO, 6.11b, 6.12b, execution and serviceability verify the largest effect and, when it reverses, the smallest one (rows ending in `.min`) against the same resistance or criterion; enter the smaller resistance when the member is not symmetric. A seismic action acts in both senses whatever its entered sign. EQU has one sense: destabilising effects are positive.
- Checks per member: STR, GEO, EQU, accidental 6.11b and seismic 6.12b (against the R_d,STR and R_d,GEO entered for that situation; without an entry the check uses the value of the persistent situation, and a warning names this assumption), serviceability against C_d, A1.4 deflection (w1 + w2 + w3 - w_c, w3), vibration, frame and storey drift, material, geometry and analysis values, fatigue range of the frequent combination, maximum minus minimum (above its resistance it fails, or only warns when the damage sum of a spectrum verifies the member). An entry that is missing or 0 and may be forgotten (an action without an effect row or magnitude, the altitude beside snow, a deflection, a criterion C_d, a mean value) never makes a check pass: the check stays open as "Unverified basis" and names the field, unless the other entries already prove a failure. An influence of 0 says that the action does not reach the member.
- Checks per project: K_FI by reliability class, reliability versus consequence class, Table 2.1, Annex B levels, Annex C beta with P_f, traffic groups (parts of one load group without a common group id fail, different load groups under one id warn), bridge serviceability (A2) including rail acceleration, twist, end rotation and resonance. No resonance is estimated, and the check stays open, when a train would need more than 300 s to cross the deck at 0.36 times the line speed. For a rail deck the smaller of the entered limit and the limit of the standard governs acceleration, twist and deflection; a met resonance estimate stays open, because it does not replace the dynamic analysis.
- Checks from the analysis tables of the model: Palmgren-Miner damage from the fatigue spectra, FORM with alphas and partial factors from the reliability analyses (Annex C), design from tests from the test series (Annex D).
- Design cases: every entry of the catalogue E90.01 to E90.30 can be added to the model as a case.

### Not covered

- The equation (6.10 or 6.10a/b) follows from the annex and the kind of structure and cannot be selected.
- K_FI is not a field of its own: it follows the reliability class or a project override.

### Unverified values

All of them. Those that most need a source: A2.4(A) gamma_G 1.05/0.95 and gamma_Q; rail gamma_Q 1.45; A2.4(C) gamma_Q 1.15/1.25/1.30; all A2 psi rows (road gr1a to gr5, footbridge, rail, thermal 0.8 in DE); "6.10 only" and the simplified bound 1.35 in NA-DE; A1.4 ratios (L/250, L/300, H/500, h/300, 3 Hz); footbridge accelerations 0.7/0.2/0.4/0.1; rail acceleration, twist table, L/600; gamma_M timber 1.3 and gamma_M other; the altitude basis of the snow split (NN + 1000 m).

### 3D views

- Members left to right with supports, span dimension, clause badge and failure glyphs (yielding, overturning, sliding, fatigue).
- Serviceability deflected shape w_net,fin as an exaggerated overlay (automatic, up to x200) with the stacked dimension lines w1, w2, w3, w_c and the L/n limit; first-mode ghost under the minimum frequency.
- Bridge deck over each bridge serviceability entity with deflection, vibration ghost and labels for acceleration, twist and deflection.
- Action glyphs (line, point, impact) on every member they affect; glyph size is gamma x psi x action of the active combination; an action outside the active combination stays as a ghost at its characteristic value. Badges show consequence class, reliability class with K_FI, beta against the Table B2 target, annex and provisional psi rows.
- A combination selector entity picks the active combination; selecting a check selects its combination.

### Diagrams (each with a table twin)

Combination matrix (gamma x psi, leading action hatched, active column framed), psi factors per category (dotted when unverified), reliability (P_f over beta, RC1 to RC3 targets, draggable beta marker), FORM (reliability circle; the Annex C.7 design point of the project, and the calculated point of each reliability analysis), Annex D k_n with the test series, fatigue S-N with the bins and damage of the spectrum, or 2 x 10^6 cycles for a member without one.

### Editing

- Handles: member span, pre-camber, magnitude of every action (gk, qk, ad, aEk), combination selector (stepper), the beta marker in the reliability diagram. Dimension lines w1, w2, w3 are bound to their fields. The markers of the fatigue diagram and the matrix are read-only.
- Rows of actions, members, effects, spectra, analyses, test series, overrides and cases can be inserted, changed and removed; the kind of structure can be changed.
- The active combination follows the selector or the selected check.

### Examples

Full catalogue example, Road bridge showcase, High Consequence Office, Rail Bridge (compliant and failing), Accidental Seismic (compliant and failing), Fatigue (compliant and failing).

1. Open "Rail Bridge Failing" and select a failing row in the checks window; its combination becomes the active one.
2. Change the span of a member with its handle; the deflection limit L/n and the checks follow the new span.
3. Open "High Consequence Office" and change the reliability class; K_FI and the beta target change with it.

Tests: the specification examples E90-01 to E90-09 and E90-15 are encoded in the kernel tests; 78 catalogue cases are compared with an independent Python oracle (scipy for Phi and FORM), each also without each of its inputs: a design case asks for a missing input by name and never replaces it by a value. Only the serviceability limits of the annex apply without an own entry, and the row names their registry id.

### Handcrafted workspace

Modes: Combinations, Reliability, Fatigue. Signature windows:

- Combination matrix: one row per combination with gamma x psi of every action, and gamma and psi of each action as annex value or project override. An override is set per action and factor; the combination rows are read-only. Long lists scroll, the drawing is in the Diagrams window.
- Reliability: CC, RC, K_FI with override, reference period, target beta against the computed beta, P_f and verdict.
- Fatigue spectra: Δσ_C, Δσ, n, N, n/N and D, for every member and every bin in one scrolling list.

Source: `🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted`, mounted in the editor and the viewer; the viewer renders the same windows read-only.

## Deutsch

### Stand

Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft: Alle 323 Werte zu EN 1990 im Register sind als ungeprüft gekennzeichnet. Ein Nachweis, der erfüllt ist oder warnt und einen solchen Wert liest, endet als "Ungeprüfte Grundlage"; ein nicht erfüllter Nachweis bleibt nicht erfüllt. Auch ein erfüllter Nachweis mit einem Wert, der nur im Code steht (Tabellen 2.1, B3, B4, B5, D1, die 100 Jahre einer Brücke), bleibt offen, ebenso ein erfülltes Bemessungsmaß, weil das Modell die ungünstige Seite nicht nennt. Erfüllt sein können nur Nachweise, die allein eingegebene Werte vergleichen, zum Beispiel die Bemessungsfestigkeit eines Materials.

### Was abgedeckt ist

- Einwirkungskombinationen: Gl. 6.10; 6.10a/6.10b nur für Gebäude im EN-Anhang (NA-DE und Brücken verwenden 6.10). Die Materialnormen verwenden immer 6.10, das auf der sicheren Seite liegt; im EN-Anhang kann ihre Bemessungswirkung daher größer sein. Jeder STR- und GEO-Nachweis nennt seine Gleichung. Außerdem 6.11b außergewöhnlich, 6.12b Erdbeben, 6.14b bis 6.16b Gebrauchstauglichkeit; führende und begleitende Einwirkungen, sich gegenseitig ausschließende Gruppen (Gruppenfeld der veränderlichen Einwirkung, Verkehrsgruppen), günstige veränderliche Einwirkungen entfallen, K_FI nur auf ungünstige Einwirkungen. EQU verwendet Satz A, STR und GEO Satz B, GEO mit Satz C ist ein eigener Nachweis.
- Teil- und Kombinationsbeiwerte aus den Tabellen A1.1, A2.1 bis A2.3 (Schnee-Trennung bei 1000 m in beiden Anhängen).
- Beide Richtungen einer Wirkung: STR, GEO, 6.11b, 6.12b, Bauzustand und Gebrauchstauglichkeit weisen die größte und bei Vorzeichenwechsel auch die kleinste Wirkung (Zeilen mit der Endung `.min`) gegen denselben Widerstand oder dasselbe Kriterium nach; bei unsymmetrischen Bauteilen den kleineren Widerstand eingeben. Eine Erdbebeneinwirkung wirkt unabhängig vom eingegebenen Vorzeichen in beide Richtungen. EQU hat eine Richtung: Destabilisierende Wirkungen sind positiv.
- Nachweise je Bauteil: STR, GEO, EQU, außergewöhnlich 6.11b und Erdbeben 6.12b (gegen R_d,STR und R_d,GEO, die für diese Situation eingetragen sind; ohne Eintrag verwendet der Nachweis den Wert der ständigen Situation, und eine Warnung nennt diese Annahme), Gebrauchstauglichkeit gegen C_d, Durchbiegung A1.4 (w1 + w2 + w3 - w_c, w3), Schwingungen, Rahmen- und Stockwerksverschiebung, Material-, Geometrie- und Berechnungswerte, Ermüdungsschwingbreite der häufigen Kombination, Maximum minus Minimum (über ihrem Widerstand nicht erfüllt, oder nur eine Warnung, wenn die Schädigungssumme eines Kollektivs das Bauteil nachweist). Ein Eintrag, der fehlt oder 0 ist und vergessen sein kann (eine Einwirkung ohne Wirkungszeile oder Größe, die Höhe neben Schnee, eine Durchbiegung, ein Kriterium C_d, ein Mittelwert), lässt keinen Nachweis bestehen: Der Nachweis bleibt als "Ungeprüfte Grundlage" offen und nennt das Feld, es sei denn, die übrigen Einträge belegen bereits, dass er nicht erfüllt ist. Ein Einfluss von 0 sagt, dass die Einwirkung das Bauteil nicht erreicht.
- Nachweise je Projekt: K_FI nach Zuverlässigkeitsklasse, Zuverlässigkeits- gegen Schadensfolgeklasse, Tabelle 2.1, Anhang-B-Stufen, Anhang C Beta mit P_f, Verkehrsgruppen (Teile einer Lastgruppe ohne gemeinsame Gruppen-Id gelten als nicht erfüllt, verschiedene Lastgruppen unter einer Id ergeben eine Warnung), Brückengebrauchstauglichkeit (A2) einschließlich Beschleunigung, Verwindung, Endtangentenwinkel und Resonanz bei Eisenbahnbrücken. Braucht ein Zug beim 0,36-Fachen der Streckengeschwindigkeit mehr als 300 s über das Deck, wird keine Resonanz abgeschätzt und der Nachweis bleibt offen. Bei einer Eisenbahnbrücke gilt für Beschleunigung, Verwindung und Durchbiegung der kleinere Wert aus eingegebener Grenze und Grenze der Norm; eine erfüllte Resonanzschätzung bleibt offen, weil sie die dynamische Berechnung nicht ersetzt.
- Nachweise aus den Analysetabellen des Modells: Palmgren-Miner-Schädigung aus den Ermüdungskollektiven, FORM mit Alphas und Teilsicherheitsbeiwerten aus den Zuverlässigkeitsanalysen (Anhang C), Bemessung durch Versuche aus den Versuchsreihen (Anhang D).
- Bemessungsfälle: Jeder Eintrag des Katalogs E90.01 bis E90.30 lässt sich dem Modell als Fall hinzufügen.

### Nicht abgedeckt

- Die Gleichung (6.10 oder 6.10a/b) folgt aus Anhang und Tragwerksart und ist nicht wählbar.
- K_FI ist kein eigenes Feld: Es folgt der Zuverlässigkeitsklasse oder einer Projektvorgabe.

### Ungeprüfte Werte

Alle. Am dringendsten fehlt eine Quelle für: A2.4(A) gamma_G 1,05/0,95 und gamma_Q; Bahn gamma_Q 1,45; A2.4(C) gamma_Q 1,15/1,25/1,30; alle A2-psi-Zeilen (Straße gr1a bis gr5, Fußgängerbrücke, Bahn, Temperatur 0,8 in DE); "nur 6.10" und die vereinfachte Schranke 1,35 im NA-DE; A1.4-Verhältnisse (L/250, L/300, H/500, h/300, 3 Hz); Beschleunigungen Fußgängerbrücke 0,7/0,2/0,4/0,1; Beschleunigung Bahn, Verwindungstabelle, L/600; gamma_M Holz 1,3 und gamma_M sonstige; die Höhenbasis der Schneetrennung (NN + 1000 m).

### 3D-Ansichten

- Stäbe von links nach rechts mit Lagern, Spannweitenmaß, Abschnittsplakette und Versagenssymbolen (Fließen, Kippen, Gleiten, Ermüdung).
- Verformte Gebrauchslage w_net,fin als überhöhte Überlagerung (automatisch, bis x200) mit den gestapelten Maßlinien w1, w2, w3, w_c und der L/n-Grenze; Geisterbild der ersten Eigenform unterhalb der Mindestfrequenz.
- Brückenplatte über jedem Brücken-Gebrauchstauglichkeitsobjekt mit Durchbiegung, Schwingungsgeist und Beschriftungen für Beschleunigung, Verwindung und Durchbiegung.
- Lastsymbole (Linie, Punkt, Anprall) an jedem betroffenen Stab; die Größe ist gamma x psi x Einwirkung der aktiven Kombination; eine Einwirkung außerhalb der aktiven Kombination bleibt als Geisterbild mit dem charakteristischen Wert. Plaketten zeigen Schadensfolgeklasse, Zuverlässigkeitsklasse mit K_FI, Beta gegen den Zielwert aus Tabelle B2, Anhang und vorläufige psi-Zeilen.
- Ein Kombinationswähler bestimmt die aktive Kombination; die Wahl eines Nachweises wählt seine Kombination.

### Diagramme (jeweils mit Tabellenzwilling)

Kombinationsmatrix (gamma x psi, führende Einwirkung schraffiert, aktive Spalte umrahmt), psi-Beiwerte je Kategorie (gepunktet, wenn ungeprüft), Zuverlässigkeit (P_f über Beta, Ziele RC1 bis RC3, ziehbarer Beta-Marker), FORM (Zuverlässigkeitskreis; der Bemessungspunkt des Projekts nach Anhang C.7 und der berechnete Punkt jeder Zuverlässigkeitsanalyse), Anhang D k_n mit den Versuchsreihen, Ermüdung S-N mit den Klassen und der Schädigung des Kollektivs oder 2 x 10^6 Zyklen für ein Bauteil ohne Kollektiv.

### Bearbeiten

- Griffe: Stabspannweite, Überhöhung, Größe jeder Einwirkung (gk, qk, ad, aEk), Kombinationswähler (Schrittschalter), der Beta-Marker im Zuverlässigkeitsdiagramm. Die Maßlinien w1, w2, w3 sind an ihre Felder gebunden. Die Marker im Ermüdungsdiagramm und in der Matrix sind nur lesbar.
- Zeilen von Einwirkungen, Bauteilen, Wirkungen, Kollektiven, Analysen, Versuchsreihen, Projektvorgaben und Fällen lassen sich einfügen, ändern und entfernen; die Tragwerksart ist änderbar.
- Die aktive Kombination folgt dem Wähler oder dem gewählten Nachweis.

### Beispiele

Vollständiges Katalogbeispiel, Straßenbrücken-Gesamtbeispiel, Büro mit hoher Schadensfolge, Eisenbahnbrücke (konform und nicht konform), Außergewöhnlich/Erdbeben (konform und nicht konform), Ermüdung (konform und nicht konform).

1. "Eisenbahnbrücke — nicht konform" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen; ihre Kombination wird die aktive.
2. Die Spannweite eines Stabs mit seinem Griff ändern; die Grenze L/n und die Nachweise folgen der neuen Spannweite.
3. "Büro mit hoher Schadensfolge" öffnen und die Zuverlässigkeitsklasse ändern; K_FI und das Beta-Ziel ändern sich mit.

Tests: Die Spezifikationsbeispiele E90-01 bis E90-09 und E90-15 sind in den Kerntests kodiert; 78 Katalogfälle werden mit einem unabhängigen Python-Orakel verglichen (scipy für Phi und FORM), jeder auch ohne jede seiner Eingaben: Ein Nachweisfall nennt eine fehlende Eingabe und ersetzt sie nie durch einen Wert. Nur die Gebrauchstauglichkeitsgrenzen des Anhangs gelten ohne eigenen Eintrag; die Zeile nennt dann ihre Register-ID.

### Handgefertigter Arbeitsbereich

Modi: Kombinationen, Zuverlässigkeit, Ermüdung. Hauptfenster:

- Kombinationsmatrix: eine Zeile je Kombination mit gamma x psi jeder Einwirkung sowie gamma und psi jeder Einwirkung als Anhangswert oder Projektvorgabe. Eine Vorgabe gilt je Einwirkung und Beiwert; die Kombinationszeilen sind nur lesbar. Lange Listen werden gescrollt, die Zeichnung steht im Fenster Diagramme.
- Zuverlässigkeit: CC, RC, K_FI mit Vorgabe, Bezugszeitraum, Zielwert Beta gegen das berechnete Beta, P_f und Bewertung.
- Ermüdungskollektive: Δσ_C, Δσ, n, N, n/N und D, für jedes Bauteil und jede Klasse in einer scrollenden Liste.

Quelle: `🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted`, eingebunden in Editor und Viewer; der Viewer zeigt dieselben Fenster nur lesbar.

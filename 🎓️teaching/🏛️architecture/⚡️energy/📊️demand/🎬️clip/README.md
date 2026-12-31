# EnergyBalance — Full Video

Presents the **EnergyBalance series** inside the shared virtual semio UI. The navbar and footer stay visible while its lesson window zooms in from the five-window canvas and returns to the identical overview.

1. Kapitel 1 — Die Energiebilanz des Gebäudes
2. Kapitel 2 — Regelwerk & Klimadaten
3. Kapitel 3 — Bedarf vs. Leistung
4. Kapitel 4 — Von der Nutzenergie zur Endenergie
5. Kapitel 5 — Primärenergie & das GModG
6. Kapitel 6 — Der Energieausweis
7. Kapitel 7 — Theorie vs. Praxis

Entry file: [`🐍️.py`](./🐍️.py)

This is the fifth video in the curriculum, after `1_physical_fundamentals/`,
`2_ventilation/`, `3_heating/`, and `4_cooling/`.

---

## The through-line

The series is one continuous calculation, not seven topics. Each chapter hands
the next one a number:

| Step | Quantity | Where it comes from |
|------|----------|---------------------|
| Bilanz | `Q_h = Q_l − η · Q_g` (`Q_l = Q_T + Q_V`, `Q_g = Q_S + Q_i`, DIN V 4108-6:2003-06) | Kapitel 1, from the Heating/Cooling flows |
| Verfahren | 12 Monatsbilanzen, Klimadaten, `G_{t,20/15}` (bezogen auf `θ_i = 20 °C`, Heizgrenze `θ_HG = 15 °C`), `F_Gt = 0,024 · G_{t,20/15}` | Kapitel 2 |
| Leistung ≠ Energie | `Q̇_H in kW` vs. `Q_h in kWh/a` | Kapitel 3 |
| Anlagenkette | Nutzenergie `Q_h` → Endenergie `Q_E = Q_h · e_E` | Kapitel 4 |
| Vorkette | Endenergie `Q_E` → Primärenergie `Q_P = Q_E · f_P` (`e_P = e_E · f_P`) | Kapitel 5 |
| Ergebnis | Effizienzklasse auf dem Ausweis | Kapitel 6 |
| Realität | Bedarf ≠ Verbrauch | Kapitel 7 |

The building blocks of `Q_V` (airflow `V̇ = V·n`, `ρ·c_p = 0,34 Wh/(m³K)` for `ρ ≈ 1,2 kg/m³` at 20 °C, `Δθ`, `η_WRG`) come
from the Lüftung video (`2_ventilation/`); Kapitel 1 only sums them into the loss side.

After the introductory excerpt from the earlier heating calculation, one schematic worked example runs through Kapitel 4 to 7 unchanged, so the
numbers on screen stay the same building throughout:

```
Q_h  = 100 kWh/(m²·a)   (Nutzenergie)
  · e_E = 1,04 · 1,08 · 1,06 · 1,05 ≈ 1,25 (Gaskessel)  → Q_E = 125 kWh/(m²·a) (Endenergie) → · f_P = 1,1 → Q_P ≈ 138 kWh/(m²·a) (Primärenergie) → Klasse D
  · e_E = 1,04 · 1,08 · 1,06 · 0,26 ≈ 0,31 (Wärmepumpe) → Q_E =  31 kWh/(m²·a) (Endenergie) → · f_P = 1,5 → Q_P ≈  47 kWh/(m²·a) (Primärenergie) → Klasse A
```

Where each number lives, so a change is made once:

| Value | Source of truth | Mirrored in |
|-------|-----------------|-------------|
| `e_ce`, `e_d`, `e_s`, `e_g` (formerly DIN V 4701-10:2003-08, zurückgezogen; now DIN/TS 18599-5:2025-10: Übergabe, Verteilung, Speicherung, Erzeugung) and `Q_E` | `♨️system-losses/🐍️.py` (`E_*`, `E_E_*`, `Q_E_GAS`, `Q_E_WP`) | `🏭️primary-energy/🐍️.py` (`E_E_*`) |
| `f_P` (GModG Anlage 4), `Q_P`, example GModG limit | `🏭️primary-energy/🐍️.py` | `🧪️practice/🐍️.py` (`CHAIN_*`) |
| displayed `Q_E` and the efficiency class | `🏷️certificate/🐍️.py` (`GAS_END`, `WP_END`, `_class_letter`) | `🧪️practice/🐍️.py` |

The gas boiler is a new condensing boiler with an efficiency of 0,95 (gross calorific value), so `e_g = 1/0,95 ≈ 1,05`.

Kapitel 5 Beat 4 compares both against the reference building: from 1 January 2027 a new residential building may need at most
as much primary energy as its reference building (GModG § 15, Anlage 1), without a further factor. The **schematic** reference value is
`100 · 1,04 · 1,08 · 1,06 · 0,75 ≈ 89 kWh/(m²·a)` with the technology-neutral heat generator `f_P = 0,75`. The real
value is building-specific; the beat labels it as an example on screen.

The monthly balance of Kapitel 2 uses the losses and gains of the recap house at 20 °C indoors (January 3097 and 459 kWh, July 376 and 713 kWh).
The July losses of the recap (1054 kWh) count up to 26 °C and belong to the cooling case. Internal gains are 45 Wh/(m²·d) on 160 m² Nutzfläche.

Standards cited per beat via the `reference_chip()` chip, always built from the registry `🏗️authoring/📚️references` with edition and keyword locator (verified 2026-11-13):
GModG in the version of 1 January 2027 (formerly GEG; Art. 2 of the act of 23 July 2026, BGBl. 2026 I Nr. 226): § 15 and Anlage 1 (reference building), § 20 (names DIN/TS 18599:2025-10), § 43 (rising share of climate-friendly fuels in new gas and oil heating), § 22 and Anlage 4 (primary energy factors), §§ 79–87 and Anlage 10 (Energieausweis); the 65-%-rule of §§ 71–73 is repealed.
DIN V 4108-6:2003-06 (zurückgezogen, kept for the symbol notation `Q_h`, `Q_l`, `Q_g`; its status chip is shown once in `🔁️recap/Beat1_Bilanzgrenze`): keyword locators symbols, transmission and ventilation losses, internal and solar gains, utilisation factor, climate data, heating-period method (`Q_l = 0,024 · (H_T + H_V) · G_{t,20/15}`). Clause numbers are not cited because the withdrawn text could not be checked.
DIN/TS 18599:2025-10 (Teile 1, 2, 5, 10; replaces DIN V 18599:2018-09); DIN V 4701-10:2003-08 (zurückgezogen, successor DIN/TS 18599-5:2025-10); DIN EN 12831-1:2017-09 Abschn. 6 with DIN/TS 12831-1:2020-04; VDI 2078:2015-06; DIN 4108-2:2026-05 (named in GModG § 14); VDI 4645:2023-04; VDI 4650 Blatt 1:2024-02; VOB/C DIN 18380:2019-09.

---

## Render

From the workspace root, the repository entry provisions the pinned Python environment:

```sh
repo tools exec bun -- 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts render --language de --video energy_balance --profile preview --jobs 4 --output-root ./videos --no-play
```

Use `--profile preview` (480p15, swap morphs) or `--profile final` (1080p30, full morphs); `--fps` and `--resolution` remain explicit overrides. The renderer constructs each canonical source beat once, selects the declared narration sequences, assembles ordered chapters, and presents the complete lesson inside its virtual window. Video and optional source audio use identical cut boundaries; silent zoom transitions pad both ends. Source-aware complete-clip caches support cancellation and restarting; Manim partial caches stay disabled. Add `--chapter <chapter-identifier>` to render a selected chapter inside the same virtual window. Pass --language en for English chrome; the authored teaching content retains its recorded language. Chapter identifiers are declared in the curriculum JSON; lesson entry files expose `compose(language="de", chapters=[...], **settings)`.

The movie of a preview job is `<output-root>/preview/<language>/<audience>/rendered/Full_EnergyBalance_<audience>_<language>_480p15.mp4` and that of a final job `<output-root>/final/<language>/<audience>/rendered/Full_EnergyBalance_<audience>_<language>_1080p30.mp4`, each with `.render.json` and `.export.json` provenance. Private raw segment media and logical chapter clips stay under the chosen output root.

## Chapter Identifiers and Beats

| Chapter identifier | Content |
|-------------|---------|
| `EnergyBalance_01_Energiebilanz` | Kapitel 1 |
| `EnergyBalance_02_RegelwerkKlima` | Kapitel 2 |
| `EnergyBalance_03_BedarfVsLeistung` | Kapitel 3 |
| `EnergyBalance_04_NutzZuEndenergie` | Kapitel 4 |
| `EnergyBalance_05_Primaerenergie` | Kapitel 5 |
| `EnergyBalance_06_Energieausweis` | Kapitel 6 |
| `EnergyBalance_07_TheorieVsPraxis` | Kapitel 7 |

The first segment of `EnergyBalance_01_Energiebilanz` is `🗺️roadmap` `Beat1_Fahrplan`, the Fahrplan of the whole video: seven cards, one per chapter (Bilanz `Q_h, Q_c`, taken over from the heating and cooling videos → Klima `θ_e, G_{t,20/15}` → Leistung `Q̇_H, Q_h` → Endenergie `e_E, Q_E` → Primärenergie `f_P, Q_P` → Ausweis → Praxis). It is declared as data on the shared `🏗️authoring/🗺️roadmap` builder; keep its steps in sync with renamed chapters.

| Chapter | Beat | Idea |
|---------|------|------|
| 1 | `Beat1_Bilanzgrenze` | Bilanzgrenze & Energieerhaltung |
| 1 | `Beat2_Verlustseite` | `Q_l = Q_T + Q_V` (Übergangsmonat, `Δθ = 10 K`), Wärmebrückenzuschlag |
| 1 | `Beat3_Gewinnseite` | `Q_g = Q_S + Q_i`, Ausnutzungsgrad `η` |
| 1 | `Beat4_WinterUndSommer` | dieselbe Bilanz, `Q_h = Q_l − η · Q_g` im Januar, `Q_c = Q_g − η_c · Q_l` im Juli |
| 2 | `Beat1_GEGundNormen` | GModG → DIN/TS 18599:2025-10 → Nachbarnormen |
| 2 | `Beat2_Monatsbilanz` | warum kein Jahresmittel |
| 2 | `Beat3_Klimadaten` | `θ_e`, `I_s`, Testreferenzjahr |
| 2 | `Beat4_Gradtagszahl` | Innentemperatur `θ_i`, Heizgrenze, `G_{t,20/15}`, `F_Gt` |
| 3 | `Beat1_LeistungUndEnergie` | Höhe vs. Fläche einer Leistungskurve |
| 3 | `Beat2_Normheizlast` | `Q̇_H` aus `(H_T + H_V) · Δθ`, Gewinne bewusst ignoriert |
| 3 | `Beat3_Jahresdauerlinie` | Spitze, Fläche, Vollbenutzungsstunden |
| 3 | `Beat4_RichtigAuslegen` | Unter- und Überdimensionierung, Takten |
| 4 | `AnlagenVerluste`, clauses `chain`–`sum` | excerpt from the earlier heating calculation |
| 4 | `Beat2_UebergabeVerteilungSpeicherung` | Vorlauftemperatur, Rohr- und Speicherverluste |
| 4 | `Beat3_Erzeugung` | Wirkungsgrad, Brennwert, Jahresarbeitszahl |
| 4 | `Beat4_Anlagenaufwandszahl` | `e_E = e_ce · e_d · e_s · e_g` |
| 5 | `Beat1_DreiBilanzgrenzen` | Raum / Zähler / Quelle |
| 5 | `Beat2_Primaerenergiefaktor` | `f_P` je Energieträger |
| 5 | `Beat3_Rechenbeispiel` | ein Gebäude, zwei Anlagen |
| 5 | `Beat4_Referenzgebaeude` | der Grenzwert ist das eigene Gebäude |
| 6 | `Beat1_BedarfVsVerbrauch` | berechnet vs. gemessen |
| 6 | `Beat2_DieSkala` | A+ … H, beide Beispielgebäude verortet |
| 6 | `Beat3_PflichtangabenUndFolgen` | Inserat, Effizienzklasse, Empfehlungen |
| 7 | `Beat1_BerechnungVsAbrechnung` | genormte Randbedingungen, Prebound/Rebound |
| 7 | `Beat2_HydraulischerAbgleich` | Durchfluss folgt Widerstand, nicht Bedarf |
| 7 | `Beat3_SerienAbschluss` | die fünf Videos als eine Rechnung |

## Authoring

Each named chapter owns its scene at `🐍️.py`, optional narration tool at `🔊️speech/🐍️.py`, composition tool at `🏗️composition/🐍️.py`, and timing/trace JSON under their respective semantic directories. The language-neutral curriculum descriptor at `../../🎬️clip/🔣️.json` controls the complete source order. Shared fonts, visual primitives and tool interfaces live under `../../🏗️authoring`.

Narration synthesis requires explicitly configured provider credentials. The complete silent lesson needs no external TTS account. Keep measured narration timing aligned when changing a beat. Set `LAYOUT_CHECK=1` in the environment to enable the authored layout guard while rendering.

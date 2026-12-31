# Ventilation — Full Video

Presents the **Ventilation series** inside the shared virtual semio UI. The navbar and footer stay visible while its lesson window zooms in from the five-window canvas and returns to the identical overview.

1. Kapitel 1 — Warum lüften?
2. Kapitel 2 — Wie viel Luft?
3. Kapitel 3 — Was die Luft trägt
4. Kapitel 4 — Natürliche Lüftung
5. Kapitel 5 — Mechanische Lüftung und Wärmerückgewinnung
6. Kapitel 6 — Übergabe an Heizung und Kühltechnik

Entry file: [`🐍️.py`](./🐍️.py)

This is the second video in the curriculum, after `1_physical_fundamentals/` and
before `3_heating/`, `4_cooling/`, and `5_energy_balance/`.

---

## Why this video comes before Heating and Cooling

Ventilation affects heating **and** cooling: the air change rate matters in winter
(heat leaves with the air) exactly as in summer (heat and moisture arrive with the
air). It is therefore explained once, season-neutral, and Heating and Cooling only
plug their own season into it:

| Quantity | Defined in | Heating uses it as | Cooling uses it as |
|----------|------------|--------------------|--------------------|
| `V`, `n`, `V̇ = V·n` (= `q_v,R`) | Kapitel 2 | `Q̇_V = V̇·c_Luft·Δθ` (Q̇ is the heat flow in all videos, index V = ventilation) | `q_v,R` in `Q̇_V = ρ·c_p·Δθ·q_v,R` |
| `c_Luft = ρ·c_p / 3600 ≈ 0,34 Wh/(m³·K)` (ρ ≈ 1,2 kg/m³ at 20 °C, 1,27 kg/m³ at 5 °C; the norm uses the fixed 0,34) | Kapitel 3 | winter factor | summer factor |
| `Δθ` (signed), `Δx` | Kapitel 3 | `Δθ = 20 K`, latent part by convention not counted | `Δθ = 6 K`, `Δx = 4,5 g/kg` |
| `η_WRG = (θ_ZUL − θ_AUL) / (θ_ABL − θ_AUL)` | Kapitel 5 | `Q̇_V,sens·(1 − η_WRG)` | cold recovery |
| duct `A = q_v,R / v_m`, `r = √(A/π)` | Kapitel 5 | — | sizing method for the cooling airflow |
| night / window / cross / stack ventilation | Kapitel 4 | Stoß- vs. Kipplüftung | free cooling, night discharge |

Kapitel 6 closes with the hand-over: what Heating takes (`Q̇_V` = sensible part by convention; the
latent part `Q̇_V,lat = V̇·ρ·r₀·Δx` exists in winter, too, and is paid only where air is humidified) and what
Kühltechnik takes (the sum `Q̇_V = Q̇_V,sens + Q̇_V,lat`, sizing airflow, night ventilation, cold recovery).

---

## The through-line

One house, one set of numbers, from Kapitel 1 to 6:

```
V_e = 580 m³ → V ≈ 440 m³ (0,76·V_e)
n = 0,5 h⁻¹ → V̇ = 220 m³/h = 0,061 m³/s (= q_v,R)
c_Luft ≈ 0,34 Wh/(m³·K)
Winter: Δθ = 20 K → Q̇_V,sens ≈ 1500 W   → mit WRG (η = 0,8) ≈ 300 W
        Δx = 4,3 g/kg → Q̇_V,lat ≈ 770 W (Plattentauscher gewinnt nichts zurück;
                         die Heizlast zählt nach Konvention nur den sensiblen Teil)
Sommer: Δθ =  6 K → Q̇_V,sens ≈  450 W   → mit WRG (η = 0,8) ≈  90 W
        Δx = 4,5 g/kg → Q̇_V,lat ≈ 810 W (Plattentauscher gewinnt nichts zurück)
Summe:  Q̇_V = Q̇_V,sens + Q̇_V,lat: Winter 2270 W, Sommer 1260 W
        mit WRG: Winter 300 W + 770 W = 1070 W, Sommer 90 W + 810 W = 900 W
Kanal:  v_m = 2,5 m/s → A ≈ 0,0244 m² → r ≈ 0,088 m
```

Where each number lives, so a change is made once:

| Value | Source of truth |
|-------|-----------------|
| `V_e`, `V`, `n`, `V̇` | `📦️volume/🐍️.py` |
| `c_Luft`, winter/summer `Δθ`, `Δx`, `Q̇_V,sens`, `Q̇_V,lat` | `🌡️heat-flow/🐍️.py` |
| `η_WRG`, duct `v_m`, `A`, `r` | `⚙️mechanical/🐍️.py` |

Standards cited per beat via the `reference_chip()` chip, built from the registry `🏗️authoring/📚️references`: DIN EN 12831-1:2017-09, DIN/TS 18599-1:2025-10,
DIN 1946-4:2018-09, DIN 1946-6:2019-12, DIN EN 16798-1:2022-03, DIN EN 16798-3:2026-10, DIN EN 16798-7:2017-11, DIN EN 308:2022-04, VDI 2087:2006-12, DIN 4108-2:2026-05, VDI 2078:2015-06.
The "Grenzwert nach Pettenkofer" (1000 ppm CO₂): Pettenkofer (1858), *Ueber den Luftwechsel in Wohngebäuden*, München: Cotta, and Bundesgesundheitsbl. 51 (2008) 1358–1369 (Ad-hoc-AG Innenraumrichtwerte, *Gesundheitliche Bewertung von Kohlendioxid in der Innenraumluft*); the DIN 1946-6:2019-12 attribution of the old corner label was dropped because only the guideline article gives the 1000 ppm value.

---

## Render

From the workspace root, the repository entry provisions the pinned Python environment:

```sh
repo tools exec bun -- 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts render --language de --video ventilation --profile preview --jobs 4 --output-root ./videos --no-play
```

Use `--profile preview` (480p15, swap morphs) or `--profile final` (1080p30, full morphs); `--fps` and `--resolution` remain explicit overrides. The renderer constructs each canonical source beat once, selects the declared narration sequences, assembles ordered chapters, and presents the complete lesson inside its virtual window. Video and optional source audio use identical cut boundaries; silent zoom transitions pad both ends. Source-aware complete-clip caches support cancellation and restarting; Manim partial caches stay disabled. Add `--chapter <chapter-identifier>` to render a selected chapter inside the same virtual window. Pass --language en for English chrome; the authored teaching content retains its recorded language. Chapter identifiers are declared in the curriculum JSON; lesson entry files expose `compose(language="de", chapters=[...], **settings)`.

The movie of a preview job is `<output-root>/preview/<language>/<audience>/rendered/Full_Ventilation_<audience>_<language>_480p15.mp4` and that of a final job `<output-root>/final/<language>/<audience>/rendered/Full_Ventilation_<audience>_<language>_1080p30.mp4`, each with `.render.json` and `.export.json` provenance. Private raw segment media and logical chapter clips stay under the chosen output root.

## Chapter Identifiers and Beats

| Chapter identifier | Content |
|-------------|---------|
| `Ventilation_01_WarumLueften` | Kapitel 1 |
| `Ventilation_02_Luftmenge` | Kapitel 2 |
| `Ventilation_03_WaermestromLuft` | Kapitel 3 |
| `Ventilation_04_NatuerlicheLueftung` | Kapitel 4 |
| `Ventilation_05_MechanischeLueftung` | Kapitel 5 |
| `Ventilation_06_Uebergabe` | Kapitel 6 |

| Chapter | Beat | Idea |
|---------|------|------|
| 1 | `🗺️roadmap` `Beat1_Fahrplan` | der Fahrplan, erste Szene des Videos: Warum lüften → Luftmenge → Wärmestrom → natürlich → mechanisch → Übergabe (`Q̇_V` an Heizung und Kühltechnik); geteilter Baustein `🏗️authoring/🗺️roadmap` |
| 1 | `Beat1_Lueftungsbedarf` | CO₂, Feuchte, Schadstoffe — der hygienische Bedarf, ganzjährig |
| 1 | `Beat2_Lueftungsweg` | Luft durch die Öffnungen, Richtung kehrt mit der Jahreszeit um |
| 2 | `Beat1_Innenvolumen` | Brutto- zu Nettovolumen `V ≈ 0,76·V_e` |
| 2 | `Beat2_Luftwechselrate` | `n`, `V̇ = V·n`, Richtwerte von Lager bis OP |
| 2 | `Beat3_Volumenstrom` | ein Volumenstrom, zwei Schreibweisen (`V·n` = `q_v,R`) |
| 3 | `Beat1_Luftwaerme` | 1 m³ Luft, `c_Luft ≈ 0,34 Wh/(m³·K)` |
| 3 | `Beat2_SensibleWaerme` | `Q̇_V,sens = V̇·c_Luft·Δθ`, Winter und Sommer |
| 3 | `Beat3_LatenteLast` | `Q̇_V,lat = ρ·r·Δx·q_v,R` |
| 3 | `Beat4_WinterUndSommer` | eine Formel, zwei Jahreszeiten |
| 4 | `Beat1_Fensterregeln` | das Fenster als Regler |
| 4 | `Beat2_StossOderKipp` | 340 Wh gegen ≈ 830 Wh; „8 %“ = 5 min / 60 min bei `n ≈ 1 h⁻¹` (Maas (1995), Diss. Univ. Kassel, Kap. 8.2, S. 74: 0,56 … 1,38 h⁻¹) |
| 4 | `Beat3_Querlueftung` | zwei Öffnungen, `A_eff` |
| 4 | `Beat4_Auftrieb` | `Δρ(θ)` → `Δp = Δρ·g·h` → `v = √(2Δp/ρ)` → `V̇ = C_d·A·v`; Zuluftöffnung unten, Abluftöffnung oben auf sichtbarem Kamin; `Δρ(θ)` und `v(Δp)` benannt |
| 4 | `Beat5_Nachtlueftung` | Sonne, Verschattung, den Speicher entladen |
| 4 | `Beat6_GrenzenDerFreienLueftung` | Wetter, Filter, Regelung, keine Rückgewinnung; Zuluft unten, Abluft oben (kein Kurzschluss) |
| 5 | `Beat1_Grundtypen` | Abluft, Zuluft, Zu-/Abluft |
| 5 | `Beat2_Waermerueckgewinnung` | `η_WRG`, Winter 1500 → 300 W, Sommer Kälterückgewinnung |
| 5 | `Beat3_Anlagenvergleich` | Fenster, zentral, dezentral; Passivhaus |
| 5 | `Beat4_Kanalquerschnitt` | `V̇ → A → r` aus dem Außenluftstrom des Hauses (220 m³/h aus `n = 0,5 h⁻¹`; der Hygienebedarf von vier Personen ist 120 m³/h) |
| 6 | `Beat1_Zusammenfassung` | die Größen `V, n, V̇, ρ, c_Luft, Δθ, Δx, r₀, η` als eine Kette mit Summenzeile `Q̇_V` |
| 6 | `Beat2_UebergabeHeizungKuehlung` | was Heizung und Kühltechnik übernehmen |

## Authoring

Each named chapter owns its scene at `🐍️.py`, optional narration tool at `🔊️speech/🐍️.py`, composition tool at `🏗️composition/🐍️.py`, and timing/trace JSON under their respective semantic directories. The language-neutral curriculum descriptor at `../../🎬️clip/🔣️.json` controls the complete source order. Shared fonts, visual primitives and tool interfaces live under `../../🏗️authoring`.

Narration synthesis requires explicitly configured provider credentials. The complete silent lesson needs no external TTS account. Keep measured narration timing aligned when changing a beat. Set `LAYOUT_CHECK=1` in the environment to enable the authored layout guard while rendering.

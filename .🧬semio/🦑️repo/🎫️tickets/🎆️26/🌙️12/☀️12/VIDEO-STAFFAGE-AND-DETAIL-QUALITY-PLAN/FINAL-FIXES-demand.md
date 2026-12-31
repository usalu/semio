# Final fixes, Energy Balance

Findings E1 to E23 of FINAL-REVIEW.md, section 4. All changed passages were rendered in preview with the recorded voice timing and looked at again.

| No | Scene | What was done | Watched |
|---|---|---|---|
| E1 | Heating clip `AnlagenVerluste` | Done elsewhere, not touched. Same label in our own `Beat2_UebergabeVerteilungSpeicherung`: "unbeheizter Keller" stood 0.07 u from the wall; now 0.2 u free to the wall and to the storage tank. | yes |
| E2 | recap `Beat2_Verlustseite`, `lueftung` | Sentence now names the ventilation heat loss Q_V, not the load. German recorded again. | yes |
| E3 | recap `Beat3_Gewinnseite`, `fs` | A neighbouring building appears at "Nachbargebäude" and takes the lowest ray of the lower window on its roof. The overhangs were already there, their line is now stronger. The light patch on the lower floor lies where the remaining ray lands. | yes |
| E4 | regulations `Beat2_Monatsbilanz`, `Beat3_Klimadaten` | Sun, rays and I_s follow the month: about 20° in December, 22° in January, 56° in June. Rays end on the floor. For "In der Heizperiode" the sun stays low. Rays stay visible in winter. The intro of Beat 3 keeps the high sun, because the thermometer stands where the low sun would be. | yes |
| E5 | certificate `Beat2_DieSkala`, `wp_umwelt` | Sentence now says that the 69 are net, after the system losses. German recorded again, label comes at its word. | yes |
| E6 | practice `Beat3_SerienAbschluss` | Electricity bars white instead of yellow, "Strom" added to the legend when the heat pump arrives. | yes |
| E7 | roadmap | Left out: the cards and their pictures are drawn by the shared `RoadmapScene`. | - |
| E8 | recap `Beat2_Verlustseite`, `wb_wert` | At "Ohne Nachweis" a paler part of the gauge grows to the double value, with "ohne Nachweis 0,10". The value is the one of the Heating video. The stack still uses 0,05. | yes |
| E9 | recap `Beat2_Verlustseite`, `dichte` | 1,27 appears beside 1,2 at its word and is crossed out at "Die Norm rechnet aber". | yes |
| E10 | recap `Beat3_Gewinnseite` | A_N, and also t, appear only when they start to count. | yes |
| E11 | regulations `Beat2_Monatsbilanz`, `intro` | The twelve month columns light up one after the other until "Dezember". | yes |
| E12 | demand-power `Beat1_LeistungUndEnergie` | Both cards come with the first sentence and their curves are drawn; name and symbol follow at their words. | yes |
| E13 | demand-power `Beat1`, `Beat3_Jahresdauerlinie` | Beat 1: the number appears before the point moves and follows it. Beat 3: t_VL counts together with a line that grows along the base of the rectangle. The peak value no longer blinks there. | yes |
| E14 | demand-power `Beat1` | "Q̇ = 3,4 kW" removed. | yes |
| E15 | demand-power `Beat2_Normheizlast` | The design-day line leaves completely; the milder day shows Q̇ without H. | yes |
| E16 | system-losses `Beat2` | Label 0.2 u to the left. | yes |
| E17 | primary-energy `Beat1_DreiBilanzgrenzen` | Four-line block removed. The source line still names DIN/TS 18599-1. | yes |
| E18 | primary-energy `Beat3_Rechenbeispiel` | The strip is outlined and "5" stands beside it; it leaves with the next sentence. | yes |
| E19 | certificate `Beat1_BedarfVsVerbrauch` | Both people stand left and look right at the sheet; the lines cross nobody. | yes |
| E20 | primary-energy `Beat4_Referenzgebaeude` | More space after H_T. | yes |
| E21 | primary-energy `Beat4` | Gauge and number run together, at the word "65-Prozent". | yes |
| E22 | certificate `Beat3_PflichtangabenUndFolgen` | The cross now crosses out the arrow to the better house. | yes |
| E23 | practice `Beat3` | Same space before and after "=" and "≈" in all four formulas. | yes |

## Changed sentences

| Scene, clause | German | English |
|---|---|---|
| recap Beat2 `lueftung` | Den zweiten Strom trägt die Luft hinaus, den Lüftungswärmeverlust $Q_V$. Aufgebaut haben wir ihn schon im Lüftungsvideo. | The second flow is carried out by the air, the ventilation heat loss $Q_V$. We already built it up in the ventilation video. |
| certificate Beat2 `wp_umwelt` | Dazu kommt am Zähler vorbei noch Umweltwärme. Abzüglich der Anlagenverluste sind das netto $69\,\mathrm{kWh/(m^2\,a)}$. | Ambient heat is added as well, bypassing the meter. After deducting the system losses, that is a net $69\,\mathrm{kWh/(m^2\,a)}$. |

## Checks

- Pacing on all changed clips: longest pause 1.5 s, spoken share 83 to 91 %, no clause cut off.
- All 34 demand test files pass, also caption layout, narration guard and spoken formulas (one skipped as before).
- New test recap `🏘️neighbour-shade`; regulations `☀️sun` now also checks the height of sun and rays over the year.
- Chapter pictures 02, 03, 05 and 06 were drawn at their declared animation number: all filled, `🎬️clip/🔣️.json` unchanged. 01, 04 and 07 lie in scenes that did not change.

## Scenes to render again

- recap: Beat2_Verlustseite, Beat3_Gewinnseite
- regulations: Beat2_Monatsbilanz, Beat3_Klimadaten
- demand-power: Beat1_LeistungUndEnergie, Beat2_Normheizlast, Beat3_Jahresdauerlinie
- system-losses: Beat2_UebergabeVerteilungSpeicherung
- primary-energy: Beat1_DreiBilanzgrenzen, Beat3_Rechenbeispiel, Beat4_Referenzgebaeude
- certificate: Beat1_BedarfVsVerbrauch, Beat2_DieSkala, Beat3_PflichtangabenUndFolgen
- practice: Beat3_SerienAbschluss

## Second look (E24)

- Cause: `Create` traces the filled roof outline. While only a part is traced, the open shape closes itself and stands as a filled triangle for one to three frames.
- Fix: the house fades in with `FadeIn`, same duration, same number of animations.
- A scan of all 72737 frames of the finished video found six such places, the two reported ones and four more with the same cause: 00:59 recap Beat1_Bilanzgrenze, 28:10 primary-energy Beat3_Rechenbeispiel, 29:58 primary-energy Beat4_Referenzgebaeude, 31:36 certificate Beat1_BedarfVsVerbrauch, 35:19 practice Beat1_BerechnungVsAbrechnung, 40:14 practice Beat3_SerienAbschluss. All six are fixed and have to be rendered again.
- The same scan of the Heating video found none.
- Other scenes still draw a house with `Create`. There the triangle did not fall on a frame. It can appear there if their timing or frame rate changes.

## Correct content, 2027

Basis: ANSWERS-AND-DECISIONS.md. Law: GModG in the version of 1 January 2027.

| No. | What changed | Where |
|---|---|---|
| 1 Law | GEG as present law removed everywhere. It stays once as history: "Das Gebäudeenergiegesetz wird seit Juli 2026 … fortgeführt" and "vormals GEG" on the same card. § 60c GModG for the hydraulic balancing | regulations 1, 3, primary-energy 1, 2, practice 2 |
| 2 Factors | electricity 1.5, wood 0.7. The explanation "ein Fünftel / vier Fünftel erneuerbar" is gone, wood is now said to count as not zero although it grows back. Bars redrawn from the constants | primary-energy 2 |
| 3 Boiler | e_g = 1.05, e_E = 1.04 · 1.08 · 1.06 · 1.05 = 1.25, so 125, losses 25, class D, 138; heat pump 31, class A, 31.2 · 1.5 = 47. e_P 1.38 and 0.47. An older boiler stays at 118 for 100 useful, a new one 105 | system-losses 3, 4, primary-energy 3, certificate, practice 3 |
| 4 Limit | No 0.55. Generated heat of the reference building 100 · 1.04 · 1.08 · 1.06 = 119, times 0.75 = 89, and that is the limit. Heat pump 47 below, gas boiler 138 is 55 % above. § 71 dropped, then the Bio-Treppe (10, 15, 30, 60 % from 2029, 2030, 2035, 2040, § 43) | primary-energy 4 |
| 5 Certificate | Digital document, two years, only pure residential buildings, demand or consumption for existing residential buildings, advertisement after § 87 with type, date, primary energy demand, energy carrier, year, class | certificate 1, 2, 3 |
| 6 Recap 3 | 45 Wh/(m²·d) · 160 m² · 31 d = 223 kWh. Two storeys of 80 m² are filled one after the other. F_F is the "Abminderungsfaktor für den Rahmen". Source line DIN/TS 18599-10 | recap 3 |
| 7 Monthly chart | See below | regulations 2 |
| 8 Wording | "Kältebedarf" everywhere, also in the quiz (13 places). Φ is gone. Full-load hours in words, with one new sentence (`bedeutung`) | recap, regulations 1, demand-power 3, quiz |
| 9 References | `gmodg` is the 2027 version, § 71 replaced by §§ 15 and 43, older DIN editions "until 2026", new entry `cibse-guide-a` | 📚️references |

### Monthly chart, derivation

- The chart takes losses and gains from the recap clip (`loss_kwh`, `solar_kwh`, `Q_INTERN`), all relative to the losses of January.
- January: 20 °C inside, 0 °C outside, 20 K, 3097 kWh losses and 459 kWh gains, as in recap 4. The monthly mean of January was 0.75 °C and is now 0.00 °C, February 2.40 instead of 1.65 °C, so the degree days stay at 3500 Kd/a.
- July: 20 °C inside, 18.65 °C outside, 376 kWh losses, 713 kWh gains. The losses are higher than 217 kWh because the floor sees the ground, which is always 10 K colder (240 W).
- April has the irradiation of the month in recap 3 (65 kWh/m², 813 kWh gains). The other months are schematic.
- Above the heating limit of 15 °C (June to August) the gains cover the whole loss, as Beat 4 says. So no heating rest remains.
- Recap 4 now says that the 6 K lie between 20 °C outside and 26 °C in the room. Its 1054 kWh belong to the cooling case only.
- With the true relation the credited surplus is about 10 % of the rest, so "viel zu klein" became "zu klein".

### Changed sentences

| Clip, scene, clause | German | English |
|---|---|---|
| 🔁️recap Beat2 `transmission` | Bei der Transmission fließt durch jede Fläche ein Wärmestrom $\dot{Q}$. Zusammen sind sie die Last $\dot{Q}_T$, und mal Zeit wird daraus die Energie $Q_T$. | In transmission a heat flow $\dot{Q}$ passes through every surface. Together they are the load $\dot{Q}_T$, and times time this becomes the energy $Q_T$. |
| 🔁️recap Beat3 `weitere` | Dazu kommen der Sonnenschutz $F_C = 1$, der Abminderungsfaktor für den Rahmen $F_F = 0{,}70$ und der schräge Einfall $F_W = 0{,}90$. | Then there are sun protection $F_C = 1$, the reduction factor for the frame $F_F = 0.70$ and oblique incidence $F_W = 0.90$. |
| 🔁️recap Beat3 `q_i` | Für ein Einfamilienhaus setzt DIN TS 18599 Teil 10 dafür pauschal $q_i = 45\;\mathrm{Wh/(m^2\,d)}$ an. | For a single-family house DIN TS 18599 part 10 sets a flat value of $q_i = 45\;\mathrm{Wh/(m^2\,d)}$ for this. |
| 🔁️recap Beat3 `a_n` | Sie gelten für jeden Quadratmeter Nutzfläche $A_N$. Unser Haus hat zwei Geschosse, jedes misst $80\;\mathrm{m^2}$, zusammen also $160\;\mathrm{m^2}$. | They apply to every square metre of useful area $A_N$. Our house has two storeys of $80\;\mathrm{m^2}$ each, together $160\;\mathrm{m^2}$. |
| 🔁️recap Beat3 `t_i` | Über die 31 Tage des Monats sammelt sich diese Wärme an, bis wir bei $Q_i = 223\;\mathrm{kWh}$ sind. Damit steht auch der zweite Block der Gewinne. | Over the 31 days of the month this heat adds up until we reach $Q_i = 223\;\mathrm{kWh}$. With that the second block of the gains is in place too. |
| 🔁️recap Beat4 `juli` | Im Juli kippt das Bild: Die Sonne steht hoch, und zwischen $20\,\mathrm{°C}$ draußen und $26\,\mathrm{°C}$ im Raum liegen nur $\Delta\theta = 6\;\mathrm{K}$. | In July the picture tips over: the sun is high, and between $20\,\mathrm{°C}$ outside and $26\,\mathrm{°C}$ in the room there are only $\Delta\theta = 6\;\mathrm{K}$. |
| 🔁️recap Beat4 `juli_kuehlen` | Diesen Überschuss müssen wir abführen. Er heißt Kältebedarf, $Q_c = Q_g - \eta_c \cdot Q_l$. | This surplus is what we have to remove. It is called cooling demand, $Q_c = Q_g - \eta_c \cdot Q_l$. |
| ⚖️regulations Beat1 `heizlast` | Die Heizlast $\dot{Q}_H$ berechnen wir nach DIN EN 12831 Teil 1. Sie sagt, wie viel Leistung die kältesten Tage verlangen. | We calculate the heating load $\dot{Q}_H$ to DIN EN 12831-1. It tells us how much power the coldest days need. |
| ⚖️regulations Beat2 `klein` | Der rote Rest würde schrumpfen, und der Bedarf erschiene zu klein. | The red rest would shrink, and the demand would appear too small. |
| ⚖️regulations Beat3 `geg` | Für bestimmte Nachweise nach dem Gebäudemodernisierungsgesetz ist sogar festgelegt, welches Klima gilt: ein standardisiertes Referenzklima. | For certain verifications under the Building Modernisation Act it is even laid down which climate applies: a standardised reference climate. |
| ⚡️demand-power Beat3 `vollstunden` | Seine Breite ist die Fläche geteilt durch die Spitze, also der Jahresbedarf geteilt durch die Norm-Heizlast: $t_{VL} = Q_h / \dot{Q}_H$. | Its width is the area divided by the peak, that is the annual demand divided by the design heat load: $t_{VL} = Q_h / \dot{Q}_H$. |
| ⚡️demand-power Beat3 `bedeutung` | Das sind die Vollbenutzungsstunden: So lange müsste die Anlage mit voller Leistung laufen, um den ganzen Jahresbedarf zu liefern. | These are the full-load hours: that is how long the system would have to run at full power to supply the whole annual demand. |
| ⚡️demand-power Beat3 `bruchteil` | Es ist nur ein Bruchteil des Jahres, denn die volle Leistung brauchen wir selten. | It is only a fraction of the year, because we rarely need the full power. |
| ♨️system-losses Beat3 `intro` | Jetzt fehlt noch die Erzeugung. Mit dieser letzten Stufe ist unsere Kette vollständig. | Now only the generation is missing. With this last stage our chain is complete. |
| ♨️system-losses Beat3 `abgas` | Nicht alles davon wird nutzbar: Bei einem älteren Kessel gehen weitere $18\,\mathrm{kWh}$ als Abgas durch den Schornstein. | Not all of it becomes usable: in an older boiler a further $18\,\mathrm{kWh}$ leave through the chimney as flue gas. |
| ♨️system-losses Beat3 `latent` | So wird die latente Wärme nutzbar, die wir aus den Grundlagen kennen. Unserem neuen Kessel genügen deshalb $105\,\mathrm{kWh}$ Gas. | This makes the latent heat usable that we know from the fundamentals. So $105\,\mathrm{kWh}$ of gas are enough for our new boiler. |
| ♨️system-losses Beat4 `gas` | Rechnen wir das für unseren Gas-Brennwertkessel, liegt $e_{E}$ bei rund $1{,}25$. | If we calculate this for our condensing gas boiler, $e_{E}$ is about $1.25$. |
| ♨️system-losses Beat4 `gas_kwh` | Aus $100\,\mathrm{kWh/(m^2\,a)}$ Nutzenergie werden so etwa $125\,\mathrm{kWh/(m^2\,a)}$ Endenergie. | In this way $100\,\mathrm{kWh/(m^2\,a)}$ of useful energy become about $125\,\mathrm{kWh/(m^2\,a)}$ of final energy. |
| ♨️system-losses Beat4 `brueck` | Direkt vergleichen können wir $31$ und $125\,\mathrm{kWh/(m^2\,a)}$ aber noch nicht, denn das eine ist Strom und das andere Gas. | But we cannot yet compare the $31$ and the $125\,\mathrm{kWh/(m^2\,a)}$ directly. Both are final energy, yet one is electricity and the other gas. |
| 🏭️primary-energy Beat1 `geg` | Erst diese Grenze erfasst den ganzen Weg. Deshalb begrenzt das Gebäudemodernisierungsgesetz den Primärenergiebedarf, $Q_{P} = Q_{E} \cdot f_{P}$. | Only this boundary covers the whole way. That is why the Building Modernisation Act limits the primary energy demand, $Q_{P} = Q_{E} \cdot f_{P}$. |
| 🏭️primary-energy Beat2 `strom` | Unter den Energieträgern im Haushalt hat Netzstrom den höchsten Faktor, nämlich $f_{P} = 1{,}5$. | Among the energy carriers in the household, grid electricity has the highest factor, namely $f_{P} = 1.5$. |
| 🏭️primary-energy Beat2 `strom_mix` | Das liegt am Erzeugungsmix, in dem noch ein fossiler Anteil steckt. | The reason is the generation mix, which still contains a fossil share. |
| 🏭️primary-energy Beat2 `strom_geg` | Festgelegt ist dieser Wert im Gesetz, in Anlage 4 des Gebäudemodernisierungsgesetzes. | This value is laid down in law, in Annex 4 of the Building Modernisation Act. |
| 🏭️primary-energy Beat2 `holz` | Bei Holz liegt der Faktor unter eins, bei $f_{P} = 0{,}7$. | For wood the factor lies below one, at $f_{P} = 0.7$. |
| 🏭️primary-energy Beat2 `holz_rest` | Holz wächst zwar nach, trotzdem zählt es im Gesetz nicht als null. | Wood does grow back, and still the act does not count it as zero. |
| 🏭️primary-energy Beat2 `umwelt` | Als null zählt erst die erneuerbare Umweltwärme aus Luft oder Erdreich, $f_{P} = 0$. | Only the renewable ambient heat from air or ground counts as zero, $f_{P} = 0$. |
| 🏭️primary-energy Beat2 `erneuerbar` | Je kleiner der Faktor ist, desto weniger Primärenergie zählt also für dieselbe Endenergie. | So the smaller the factor, the less primary energy counts for the same final energy. |
| 🏭️primary-energy Beat2 `rechenwert` | Dabei sind die Faktoren festgelegte Rechenwerte und keine Messgrößen einzelner Lieferungen. | The factors are defined calculation values and not measurements of single deliveries. |
| 🏭️primary-energy Beat3 `end_gas` | Der Gaskessel nimmt dafür $125\,\mathrm{kWh/(m^2\,a)}$ auf. | For this the gas boiler takes in $125\,\mathrm{kWh/(m^2\,a)}$. |
| 🏭️primary-energy Beat3 `prim_wp` | Strom multiplizieren wir mit $f_{P} = 1{,}5$, hier wächst er deutlich stärker. | We multiply electricity by $f_{P} = 1.5$, here it grows clearly more. |
| 🏭️primary-energy Beat3 `ergebnis` | Am Ende stehen $138$ gegen $47\,\mathrm{kWh/(m^2\,a)}$ Primärenergie $Q_{P}$. | In the end it is $138$ against $47\,\mathrm{kWh/(m^2\,a)}$ of primary energy $Q_{P}$. |
| 🏭️primary-energy Beat3 `warum` | Das liegt an der Endenergie, auf die dieser Faktor trifft. Sie war schon vorher rund drei Viertel kleiner. | The reason is the final energy this factor is applied to. It was already about three quarters smaller before. |
| 🏭️primary-energy Beat3 `anlagenzahl` | Primärenergie durch Nutzenergie ergibt die Aufwandszahl $e_{P} = e_{E}\cdot f_{P}$: $1{,}38$ beim Gaskessel und $0{,}47$ bei der Wärmepumpe. | Primary energy over useful energy is the primary-energy expenditure figure $e_{P} = e_{E}\cdot f_{P}$: $1.38$ for the gas boiler and $0.47$ for the heat pump. |
| 🏭️primary-energy Beat4 `neutral` | Auch die Heizung ist darin vorgegeben. Sie steht für keine bestimmte Technik und rechnet mit dem Primärenergiefaktor $0{,}75$. | Its heating is given there too. It stands for no particular technology and counts with the primary energy factor $0.75$. |
| 🏭️primary-energy Beat4 `waerme` | In unserem Beispiel brauchen auch seine Räume $100\,\mathrm{kWh/(m^2\,a)}$ Wärme. Mit den Verlusten im Haus sind $119$ zu erzeugen. | In our example its rooms also need $100\,\mathrm{kWh/(m^2\,a)}$ of heat. With the losses in the house, $119$ have to be generated. |
| 🏭️primary-energy Beat4 `grenze` | Mal $0{,}75$ ergibt das einen Primärenergiebedarf $Q_{P}$ von rund $89\,\mathrm{kWh/(m^2\,a)}$. | Times $0.75$ this gives a primary energy demand $Q_{P}$ of about $89\,\mathrm{kWh/(m^2\,a)}$. |
| 🏭️primary-energy Beat4 `anteil` | Dieser Wert ist die Grenze: Ein neues Wohngebäude darf höchstens so viel Primärenergie brauchen wie sein Referenzgebäude. | This value is the limit: a new residential building may need at most as much primary energy as its reference building. |
| 🏭️primary-energy Beat4 `waermepumpe` | Die Wärmepumpe bleibt im Beispiel mit $47\,\mathrm{kWh/(m^2\,a)}$ deutlich unter dieser Linie. | In the example the heat pump stays well below this line with $47\,\mathrm{kWh/(m^2\,a)}$. |
| 🏭️primary-energy Beat4 `gaskessel` | Der Gaskessel verfehlt sie dagegen. Mit $138\,\mathrm{kWh/(m^2\,a)}$ liegt er um gut die Hälfte darüber. | The gas boiler misses it. With $138\,\mathrm{kWh/(m^2\,a)}$ it lies a good half above it. |
| 🏭️primary-energy Beat4 `treppe` | Für bestehende Gebäude gibt es nun die Bio-Treppe: Neue Gas- und Ölheizungen brauchen ab 2029 immer mehr klimafreundliche Brennstoffe. | For existing buildings there is now the Bio-Treppe instead: from 2029 new gas and oil heating needs more and more climate-friendly fuels. |
| 🏷️certificate Beat1 `intro` | Alles, was wir bisher berechnet haben, landet in einem digitalen Dokument für Käufer und Mieter: dem Energieausweis. | Everything we have calculated so far ends up in one digital document for buyers and tenants: the energy certificate. |
| 🏷️certificate Beat1 `verbrauch_monate` | Dafür verlangt Paragraf 82 Werte aus zwei Jahren, und das Gebäude darf nur dem Wohnen dienen. | For that, paragraph 82 demands values from two years, and the building may serve only for living. |
| 🏷️certificate Beat1 `wann_bestand` | Bei bestehenden Wohngebäuden haben wir dagegen meist die Wahl zwischen beiden. | For existing residential buildings we usually have the choice between the two. |
| 🏷️certificate Beat2 `gas` | Sehen wir uns unseren Entwurf mit Gaskessel an. Er braucht $125\,\mathrm{kWh/(m^2\,a)}$ Endenergie, als Erdgas am Zähler. | Let us look at our design with a gas boiler. It needs $125\,\mathrm{kWh/(m^2\,a)}$ of final energy, as natural gas at the meter. |
| 🏷️certificate Beat2 `gas_nutz` | Davon kommen $100$ als Nutzenergie $Q_{h}$ im Raum an. Die übrigen $25\,\mathrm{kWh/(m^2\,a)}$ sind Anlagenverluste. | Of that, $100$ arrive in the room as useful energy $Q_{h}$. The remaining $25\,\mathrm{kWh/(m^2\,a)}$ are system losses. |
| 🏷️certificate Beat2 `gas_klasse` | Damit landet das Gebäude in Klasse D. | This puts the building in class D. |
| 🏷️certificate Beat3 `art_wert` | Genannt werden die Ausweisart, das Ausstellungsdatum und der Primärenergiebedarf $Q_{P}$, bei uns rund $138\,\mathrm{kWh/(m^2\,a)}$. | Stated are the type of certificate, its date of issue and the primary energy demand $Q_{P}$, in our case about $138\,\mathrm{kWh/(m^2\,a)}$. |
| 🏷️certificate Beat3 `traeger` | Dann kommt der wesentliche Energieträger der Heizung, in unserem Fall Erdgas. | Then comes the main energy carrier for heating, in our case natural gas. |
| 🏷️certificate Beat3 `baujahr` | Und auch das Baujahr gehört dazu. | And the year of construction belongs there too. |
| 🏷️certificate Beat3 `klasse` | Außerdem steht die Effizienzklasse in der Anzeige. | The efficiency class appears in the advertisement as well. |
| 🏷️certificate Beat3 `buchstabe` | Bei unserem Haus folgt sie allein aus der Endenergie $Q_{E}$, und dieser eine Buchstabe wirkt am weitesten. | For our house it follows from the final energy $Q_{E}$ alone, and this one letter has the widest effect. |
| 🏷️certificate Beat3 `vergleich` | Mit ihm können Käufer und Mieter Gebäude überschlägig vergleichen, hier zum Beispiel ein A mit einem D. | With it buyers and tenants can compare buildings roughly, here for example an A with a D. |
| 🧪️practice Beat2 `pflicht` | Bei neuen wassergeführten Anlagen ab sechs Einheiten ist dieser Abgleich nach GModG § 60c sogar Pflicht. | For new water-based systems from six units upwards this balancing is even mandatory under GModG § 60c. |
| 🧪️practice Beat3 `zahlen_zaehler` | Beim Gaskessel kommen die Anlagenverluste dazu. Mit $e_{E}=1{,}25$, ohne Einheit, zeigt der Zähler $Q_{E}=125\,\mathrm{kWh/(m^2\,a)}$. | With the gas boiler the system losses are added. With $e_{E}=1.25$, which has no unit, the meter shows $Q_{E}=125\,\mathrm{kWh/(m^2\,a)}$. |
| 🧪️practice Beat3 `zahlen_quelle` | Bis zur Quelle rechnen wir mit $f_{P}=1{,}1$ weiter, auch das ohne Einheit. Dort sind es rund $Q_{P}=138\,\mathrm{kWh/(m^2\,a)}$ Primärenergie. | To the source we go on with $f_{P}=1.1$, again without a unit. There it is about $Q_{P}=138\,\mathrm{kWh/(m^2\,a)}$ of primary energy. |
| 🧪️practice Beat3 `zahlen_wp_quelle` | Mit $f_{P}=1{,}5$ für Strom sind das an der Quelle rund $Q_{P}=47\,\mathrm{kWh/(m^2\,a)}$. | With $f_{P}=1.5$ for electricity, this makes about $Q_{P}=47\,\mathrm{kWh/(m^2\,a)}$ at the source. |

### State at the stop, 29 December 2026 (disk full, restart expected)

**Done per clip.** All edits are complete, 118 Python and JSON files of demand and references parse. Every clause of every demand clip has its recorded length, the recordings are in `.🧬semio/🎓️teaching/⚡️cache/videos/speech/de/`. No clause is waiting for a recording in the demand clips. The clause `sum` of `AnlagenVerluste` belongs to Heating.

| Clip | Text and picture | Voice, longest pause | German preview looked at |
|---|---|---|---|
| recap | done | Beat1 to 4, 1.3 s | Beat2, 3, 4 |
| regulations | done | Beat1, 2, 3, 1.2 s | Beat2, 3, 4. Beat1 not (only one sentence changed) |
| demand-power | done | Beat3, 1.3 s | Beat3 |
| system-losses | done | Beat3, 4, 1.3 s | Beat2, 3, 4 |
| primary-energy | done | Beat1 to 4, 1.3 s | Beat1 to 4 |
| certificate | done | Beat1 to 3, 1.2 s | Beat1, 2. Beat3 not again after its last fix |
| practice | done | Beat2, 3 | Beat2, 3 |
| roadmap | unchanged | unchanged | not needed |

**Open**

1. certificate Beat3: look once at 32 to 46 s. The certificate type and the date must stay in the advertisement when the class appears. The fix is in the code (`*v_type` in the keep list), only the preview is missing.
2. Chapter pictures 03, 04, 05, 06, 07 at their declared animation number (24, 28, 28, 16, 24) were not drawn again. 02 (32) was drawn without an error, but the picture was not looked at. Tool: `post.py`.
3. After the final render: 30 fps check as in the earlier rounds.

**Scenes to render again**

- recap: Beat2_Verlustseite, Beat3_Gewinnseite, Beat4_WinterUndSommer
- regulations: Beat1_GEGundNormen, Beat2_Monatsbilanz, Beat3_Klimadaten, Beat4_Gradtagszahl
- demand-power: Beat3_Jahresdauerlinie
- heating calculation, reused: AnlagenVerluste (spoken total 14 100 kWh/a, new label)
- system-losses: Beat3_Erzeugung, Beat4_Anlagenaufwandszahl
- primary-energy: Beat1_DreiBilanzgrenzen, Beat2_Primaerenergiefaktor, Beat3_Rechenbeispiel, Beat4_Referenzgebaeude
- certificate: Beat1_BedarfVsVerbrauch, Beat2_DieSkala, Beat3_PflichtangabenUndFolgen
- practice: Beat2_HydraulischerAbgleich, Beat3_SerienAbschluss

**Tests, all run after the last edit of the values**

- Demand: 36 of 36 test files pass (seven of them need `SEMIO_TEACHING_PROFILE=preview`). New cases: internal gains from 45 · 160 · 31, and the monthly chart shares the gains of the recap, January at 20 K, July losses fully covered.
- Narration guard, caption layout, TeX, prose, pacing, lexicon, running example, roadmap: pass (one TeX case and three roadmap cases skipped).
- References: 9 of 10. The failing scan for designations was failing before. It lists spoken forms such as "DIN TS 18599 Teil 10" in several videos, two of them are new in recap Beat3.
- `🎬️clip/🧪️tests`: 2 failures and 7 errors. The errors come from the test output folder outside the repository. The two failures (a chapter with 2 instead of 5 segments, 135 instead of 138) concern another video than Energy Balance, the manifest was not changed in this round.

**Decision 4, agreed with the coordinator.** The monthly chart is the heating balance at 20 °C inside. It shares the gains with recap 4, its July losses are 376 kWh, and 1054 kWh belong only to the cooling case. Row 4 of ANSWERS-AND-DECISIONS.md is corrected.

**To know**

- 45 Wh/(m²·d) was read in the dena guide to the 2018 edition. The 2025 edition, which the source line names, could not be read.
- The twelve heating rests of the chart add up to about 13 900 kWh, the annual demand beside it is 11 500 kWh from the heating-period method. The chart is labelled "schematische Darstellung" and the annual bar "eigener Maßstab".
- regulations Beat3 shows a south façade with about 118 kWh/m² in July (labelled schematic), recap 4 uses 54 kWh/m² for the example windows.
- Date 15.11.2027 and year 2027 in the advertisement are invented examples (changed with E29, before 15.01.2027 and 1996).
- The older oak glyph in primary-energy 2 stays, as the brief says.

The measured scene lengths are in `🗑️generated/pd_2027.txt`.

### Open checks closed, 29 December 2026, after the restart

- **certificate Beat3:** looked at from 14 to 60 s. Type and date stay in the advertisement when the class appears.
- **Chapter pictures 02 to 07:** all drawn at their declared number. 03 (24), 05 (28), 06 (16) and 07 (24) are right. 02 goes from 32 to 38, because at 32 the gains are in the legend but not yet in the chart. 04 goes from 28 to 35, because at 28 the card shows the old boiler with 1.18; at 35 it shows the condensing boiler with 1.05.
- **regulations Beat1** and **AnlagenVerluste** (excerpt `chain` to `sum`): looked at, no change needed. The boiler label is complete and free.
- **Segment counts:** the manifest is right, the test case was stale. Chapter Cooling_04 lost three mid-cut heating excerpts on purpose in November (ticket REVISE-COOLING-INCOMPLETE-SCENES). The case now says 2 segments, 135 in total, and the later start numbers are three lower. Every scene class of the five videos is in the manifest; only `FullFinalCalculationVideo`, a collecting class in the heating calculation, is not a segment. The file passes: 34 tests, 5 skipped.

### Findings E25 to E29, 29 December 2026

No narration, subtitle or run time changed, so the voice and the scene lengths stay as they are.

| Nr | What was wrong | What was done | Looked at |
|---|---|---|---|
| E25 | The gauge with 1.18 was called "Gaskessel" | Label "Älterer Kessel" / "Older boiler"; it still turns into "Brennwertkessel" | yes |
| E26 | The line ends came from a formula that does not fit the thermometer glyph, plus a minimum length | The ends are read from the two drawn liquid columns in every frame. The line is invisible while there is no difference. The label now stands between the two thermometers, above the line, and not behind the outdoor one | yes |
| E27 | Same wrong formula. In addition the updater of the outdoor level was never on the scene, so the outdoor liquid stayed at 8 °C while the number went to -12 °C | Ends and guide lines are read from the drawn columns, and the outdoor liquid now moves with the number. The scale goes from -25 to 25 °C (before -15 to 25), so that -12 °C stands in the tube and not at the bulb | yes |
| E28 | The end stroke was 0.03 from the eave | The line is placed from the red envelope: 0.105 clear of the outer edge of the red stroke. For that the houses stand at -4.73 and -0.90 (before -4.85 and -1.10), the card "Wärmeerzeuger" at 2.1, the bar "Erzeugte Wärme" at 4.0, and the "?" limit line starts at 0.95 | yes |
| E29 | Year 1996 for a new design | Year 2027, date of issue 15.11.2027, certificate type stays "Bedarfsausweis" | yes |

**Other thermometers in Energy Balance:** the mark for the heating limit (regulations Beat4) and the mark for 20 °C (demand-power Beat4) used the same wrong formula; both now stand at the liquid level of their temperature. Practice Beat2 already used the right formula. The other thermometers have no line or mark that claims a level.

**Tests:** `recap/🧪️tests/🌡️delta-theta`, `demand-power/🧪️tests/🌡️norm-thermos` (both extended) and `primary-energy/🧪️tests/📐️house-dims` (new) measure the real mobjects. The house positions in `🎬️clip/🧪️tests/🛋️staffage-density` were updated.

### The built house is the heat pump variant, 29 December 2026

Decided after E29: the advertisement of a house of 2027 cannot show a gas boiler that misses the limit of 89.

**Seven clauses changed and recorded again** (German and English text; only the German voice exists):

| Scene | Clause | New German text |
|---|---|---|
| primary-energy Beat4 | `gaskessel` | Der Gaskessel liegt mit 138 um gut die Hälfte darüber. Deshalb bauen wir mit Wärmepumpe. |
| certificate Beat2 | `gas` | Zum Vergleich sehen wir uns zuerst den Gaskessel an. Damit bräuchte unser Entwurf 125 Endenergie als Erdgas. |
| certificate Beat2 | `wp` | Gebaut wird aber mit Wärmepumpe. Dann braucht das Gebäude nur 31 Strom, und das ist hier die Endenergie. |
| certificate Beat3 | `art_wert` | … bei uns rund 47. |
| certificate Beat3 | `traeger` | … in unserem Fall Strom für die Wärmepumpe. |
| practice Beat3 | `zahlen_zaehler` | Zum Vergleich der Gaskessel: Mit den Anlagenverlusten, also e_E = 1,25 ohne Einheit, zeigt der Zähler Q_E = 125. |
| practice Beat3 | `zahlen_wp` | Unser Haus bekommt aber die Wärmepumpe. Für dieselbe Nutzenergie kaufen wir dann nur Q_E = 31 Strom. |

**Pictures**
- certificate Beat3: 47, "Strom (Wärmepumpe)", pointer at 31, letter A in its class colour. The comparison of an A with a D and the modernisation of an existing building stay.
- certificate Beat2: the bar is called "Gaskessel (Vergleich)".
- practice Beat3: the house of the review has an outdoor unit and an electricity meter instead of the gas boiler and the gas meter. The headings are "Gaskessel zum Vergleich, …" and "Unser Haus mit Wärmepumpe". The landlord shows an A, before a D.
- certificate Beat1, practice Beat1 and Beat2: checked in code and text, nothing changed. No variant is named. The monthly bars of the consumption certificate add up to 125 a year; they stand for an existing building in use, not for our new house.

**Lengths:** primary-energy Beat4 108 s, certificate Beat2 101 s, certificate Beat3 67 s, practice Beat3 122 s; no pause over 1.2 s. `pd_2027.txt` is updated, total 40:15.

**Tests:** `🎬️clip/🧪️tests/🔗️chain` checks the built variant (values, limit, texts, pictures). All 37 demand test files and the 8 of narration, speech, running example and roadmap pass. All changed passages were looked at in low-quality previews with the recorded voice timing. Nobody listened to the new recordings.

### E30 to E33, leftovers of the change to the heat pump, 29 December 2026

| Nr | What was done | Looked at |
|---|---|---|
| E30 | practice Beat3: "Gaskessel (Vergleich)" / "Gas boiler (comparison)" stands under Q_E = 125 and Q_P = 138 from the moment each bar appears; the small bars 31 and 47 are called "Unser Haus" / "Our house" | yes |
| E31 | practice Beat3: the line ends at the power station picture of primary-energy Beat2 instead of a fuel tank | yes |
| E32 | practice Beat3: the closing house has the outdoor unit; the first outdoor unit now stands on the ground line | yes |
| E33 | system-losses Beat3 `latent`: "Einem neuen Kessel genügen deshalb 105 kWh Gas." Beat4 `gas`: "Rechnen wir das für einen Gas-Brennwertkessel, liegt e_E bei rund 1,25." English alike, both German clauses recorded again | yes |

**Text search:** no sentence, label or heading of the demand clips calls the gas boiler ours. Two places stay on purpose: primary-energy Beat1 "Der Kessel liefert sie …" (general, before the decision) and certificate Beat2 "Damit bräuchte unser Entwurf 125 … als Erdgas" (comparison in the conditional).

**Lengths:** unchanged, system-losses Beat3 99 s and Beat4 82 s, practice Beat3 122 s; `pd_2027.txt` already has these values.

**Tests:** `🎬️clip/🧪️tests/🔗️chain` has two new tests, one for the closing scene and one that searches all texts for a gas boiler called ours. All 37 demand test files and the 8 authoring ones pass. Nobody listened to the two new recordings.

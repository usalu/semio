# DIN V 18599-10:2018-09 remaining occupancy profiles

| 2018 profile | Use | Start | End | Days/year | Derived hours/year |
| --- | --- | ---: | ---: | ---: | ---: |
| 22.1 / A.22.1 | Industrial hall, heavy work | 07:00 | 16:00 | 230 | 2,070 |
| 22.2 / A.22.2 | Industrial hall, medium work | 07:00 | 16:00 | 230 | 2,070 |
| 22.3 / A.22.3 | Industrial hall, light work | 07:00 | 16:00 | 230 | 2,070 |
| 38 / A.38 | Special care | 00:00 | 24:00 | 365 | 8,760 |

The edition-specific [2018 profile description](https://energie-m.de/din18599/nutzungsprofile-2018.html) gives all four start and end times. The [2018 Annex preview](https://www.baunormenlexikon.de/norm/din-v-18599-10/ecf251bd-c128-46a5-8af5-722890af74a7) identifies the four 2018 tables and independently gives the A.38 times; the industrial and A.38 day counts are truncated in its public snippets. The [Henning dissertation, PDF p. 127](https://www.delta-q.de/wp-content/uploads/Dissertation-Steffen-Henning-komprimiert.pdf#page=127), explicitly cites DIN V 18599-10:2018-09 and supplies 230 days for all three industrial uses and the same start/end times; [PDF p. 122](https://www.delta-q.de/wp-content/uploads/Dissertation-Steffen-Henning-komprimiert.pdf#page=122) explicitly cites the 2018 table 5 and supplies all three values for profile 38. The former contains an internal arithmetic inconsistency: it calls 07:00–16:00 eleven hours. The interval actually spans nine hours; it is independently supported by the 2018 profile description. The 230-day figure is a secondary-source transcription, rather than a directly readable Annex A table value.

The [ITG/University of Kassel industrial-hall report](https://figawa.org/fileadmin/figawa/themen/hallenheizung/Studie_Langfassung.pdf#page=129) is an earlier proposal, not proof of issuance in 2018. It proposes exactly the three industrial profiles with 07:00–16:00 and 230 days, and contrasts these with the earlier two-profile 250-day baseline. It independently supports the numerical evidence while preserving edition provenance.

The [2025 profile description](https://energie-m.de/din18599/nutzungsprofile.html) numbers the three industrial profiles 22, 23 and 24, and special care 40. Those numbers must not be substituted into the 2018 catalogue. The old 2009 industrial numbering had only 22.1 and 22.2; its 22.2 was fine/light work, not the 2018 medium-work 22.2. Do not mix those editions.

## Custody and scope

Steffen Rolf Henning, Universität Kassel doctoral thesis (2024), Kassel University Press, ISBN 978-3-7376-1189-3, [DOI 10.17170/kobra-2024080510636](https://doi.org/10.17170/kobra-2024080510636). On printed p. 110 / PDF p. 127 it attributes both the 07:00–16:00 interval and 11 h/d to daily usage time, t_Nutz,d. It separately discusses an 8 h/d equipment full-use duration. The 11-hour phrase is therefore internally inconsistent, likely a transcription mistake, but no author correction was found; do not treat it as a different RLT duration without evidence. The immediately preceding context describes measured real workshop hours and distinguishes those observations from the standard profiles.

In the earlier ITG Dresden/University of Kassel report, tables 70–72, PDF pp. 129–131, explicitly distinguish 07:00–16:00 daily usage from 06:00–16:00 RLT/cooling operation, and state 230 usage days for each. This supports the interpretation of the interval but is an earlier proposal, not the issued 2018 standard. The separately edition-labelled 2018 profile listing corroborates the usage start and end. The dissertation is the edition-specific public source for the three day counts.

Proposed keys: `industrialHeavyWork2018` (A.22.1), `industrialMediumWork2018` (A.22.2), `industrialLightWork2018` (A.22.3), and `specialistCare2018` (A.38). These values represent usage hours; they must not be used as default fan schedules.

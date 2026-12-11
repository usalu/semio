# VDI 3805 Part 5 Correction Audit

The [official September 2022 correction document](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_05_luftdurchlaesse_092022.pdf) applies to Part 5:2020-03 until replaced by a new edition. Corrections 05-0003 through 05-0006 take effect 2021-03-01, 05-0015 and 05-0016 take effect 2021-08-01, and 05-0018 takes effect 2022-09-01. The [publisher's index](https://www.vdi3805.eu/vdi-richtlinienarbeit/korrekturen-zur-vdi-3805) lists September 2022 as the Part 5 correction release.

| Correction | Proven record fields |
|---|---|
| 0003 | 710.04: field 1 A6 tag, 2 integer index 1–2,147,483,647, 3 curve description A128. |
| 0004 | 710.05: same tag/index structure; field 3 installation code 1, 2, 3, 4 or 99; field 4 description when 3 is 99; 5–7 numeric roof angles and maximum flow; 8 text curve description. |
| 0005 | 710.06: same tag/index; field 3 air direction 1, 2 or 3; pressure difference 4 and flow 5 numeric and strictly positive. Flow values are ordered from largest to smallest within the associated curve. |
| 0006 | 710.07: same tag/index; field 3 installation code 1, 2 or 99; field 4 description when 3 is 99; fields 5–7 numeric minimum/maximum installation thickness and free area. Its location line says 710.05, while the actual added record is 710.07. |
| 0015 | 710.08: same tag/index; fields 3–6 numeric minimum/maximum power and temperatures; field 9 integer function 1 or 2. Fields 7 and 8 have blank format cells in the published table; the electrical connection lists examples. |
| 0016 | 710.81: same tag/index; field 3 integer stage, 4 text label, 5–7 numeric temperature rise, flow and power. It is a subset of 710.08. |
| 0018 | Adds record-100 index 16 for wall air terminals, retaining 14 and 15 and reserving 17–99 in the inserted table; 100–999 are other. |

The document does not establish a general requirement that every numeric field be positive, min ≤ max, blank fields be rejected, or a particular association of individual 710.06 or 710.81 rows with their parent instances. The conditional description's converse is not stated. 05-0008 and 05-0017 update the family structure, with 0017 adding 710.08 and 710.81. 0018 explicitly refers to 0002 and its inserted table retains 14 and 15, although its removal table repeats the earlier 14–99 reserved text. No later amendment to the requested field tables appears in this correction document. No product code was changed.

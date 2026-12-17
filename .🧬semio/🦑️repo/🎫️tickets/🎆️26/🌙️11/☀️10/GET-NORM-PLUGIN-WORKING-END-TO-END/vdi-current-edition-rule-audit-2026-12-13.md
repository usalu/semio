# VDI current-edition rule audit

The public [Part 17 corrections](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_17_armaturen_trinkwasserinstallation_022022.pdf#page=29) describe record 710.22 and exact fieldbus protocol and certification values under the 2016-01 edition. [DIN Media](https://www.dinmedia.de/de/technische-regel/vdi-3805-blatt-17/378351810) says Part 17:2025-02 replaced that edition; the BDH correction guide says corrections are integrated on revision. No publicly verified record layout for the 2025 edition was found, so 17-0025 cannot safely be implemented as a current-edition validator from that correction alone.

[VDI confirms Part 18:2013-09](https://www.vdi.de/mitgliedschaft/vdi-richtlinien/details/vdi-3805-blatt-18-produktdatenaustausch-in-der-technischen-gebaeudeausruestung-flaechenheizung-kuehlung-1), and [correction 18-0019](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_18_flaechenheizungkuehlung_042019.pdf#page=16) defines exact record 710.52 fields. The existing panel-heating corrected-fields owner already checks the family, positive bounded index, and direction 0–3. Correction 18-0017 record 710.12 is likewise present; its connection form lists examples and cross-references another table, not a complete closed code list.

The existing Part 23 record 110 checker implements the scoped retirement of indices 1–10, but its correction alone does not establish a full index domain. Do not infer the domain from its exclusion without the governing record table.

No new source-backed current-edition rule was established in this audit; no product changes or tests were made. A current Part 17 record table or another still-applicable public correction is the prerequisite to continue this candidate safely.

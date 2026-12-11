# VDI 3805 Part 26 cogeneration

The October 2018 issue covers combined heat and power generation and names Part 1:2011-10 as its normative base. The product registry now carries both titles and includes heating and electrical classifications. The generic ventilation-field requirement has been removed from this product sheet. [VDI Part 26:2018-10, sections 1–2](https://www.vdi.de/fileadmin/pages/vdi_de/redakteure/richtlinien/inhaltsverzeichnisse/2852511.pdf#page=2)

The dated basic-data check evaluates record 700, index 1–99,999, and the reported energy-efficiency class field. Codes 1–9 apply from October 2018. Correction 26-0001 adds code 10 for A+++ from November 2019. An omitted class yields no class-field conclusion. The complete native record schema remains unverified. Record 700 retains its technical fields when changing the display title, with a round-trip regression in the text I/O package. [VDI 3805 correction 26-0001](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_26_kwk_112019.pdf)

The same 14 boundary, scope, and omitted-field cases agreed across the production Rust dispatcher and SQLite. The Rust registry and SQLite also agreed across 27 published-scope cases. The schema and generated Rust overview check passed for all 15 Norms artifacts, including 89 VDI trace rows. The inferences crate uses 3,679 of 4,000 active lines.

The last completed managed native correction run passed all 18 tests before the Part 26 cases were added. Updated managed correction and native text round-trip tests are queued.

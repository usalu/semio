# Results cadence browser witness

The existing Results-during-run scenario opens a native JSON Energy document based on BESTEST 600 with a two-day period and two registrations for Zone Mean Air Temperature. Both requests use the same named Zone key. Their identities differ solely by Hourly versus Daily reporting cadence.

After the real file picker, weather choice and simulation, the test selects the authored zone and both individual traces, looking for the matching table title and chart readout lengths of 48 and 2. The real series CSV must include the same zone’s distinct cadence headers and 48 data rows. Each stored Daily value repeats through its covered hours and matches the corresponding mean of the Hourly values within 0.002 °C of CSV precision.

The strict suite requires these observations and separately witnesses bilingual authoring, deletion, and undo or redo of same-key registrations. The existing 60 scenarios and 13 release gates are retained. The neutral schema, locale labels and CSV negative controls can run independently. Actual import, simulation, chart, export and the installed-site upgrade still require the release candidate. [Reporting identity](output-frequency-integration-20270101.md) · [Public authoring](output-row-title.md)

The schema, CSV and surrounding guard suite passed 55 tests and 956 assertions in `20270101T120003457Z-12581-9satiy`.

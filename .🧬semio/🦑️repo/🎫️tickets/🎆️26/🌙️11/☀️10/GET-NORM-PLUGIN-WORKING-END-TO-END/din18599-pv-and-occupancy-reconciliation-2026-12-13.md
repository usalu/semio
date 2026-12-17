# DIN V 18599 Photovoltaic Evidence and Occupancy Reconciliation

## Photovoltaic source and report

The live monthly balance had reverted to calculating all PV generation from panel area and horizontal irradiation. Its document model, report and maintained tests still expected the documented module-plane production path. The live initializer also lacked the PV generation basis field required by the retained balance model.

Managed recovery `20261213T033725195Z-32087-58m7sd` reconciled the exact retained module-plane source from preimage event `1796984604818-000113-g1-m05`. The current SI energy conversion was preserved. The restored calculation uses validated project PV evidence before considering the indicative horizontal estimate. If the documented monthly series is invalid, it clears the allocation basis and applies zero credit. The reference building derives its balance independently of the actual PV system.

The report now shows one explicit evidence row while monthly inputs are absent, and the 12 monthly production rows once evidence is supplied. The existing native test and bilingual mounted draft test were aligned to those two outcomes and to SI-backed kWh reporting. The calculated demand cap remains an indicative monthly balance. Under the 2018 standard, §7.4 has a separate residential self-use method and §7.5 has a full grid-export method. DIN Media identifies a change to the self-use cap in the 2025 edition. The application still needs the exact edition-specific allocation branch and source fixtures to close DE-09. [2018 edition and clause preview](https://www.baunormenlexikon.de/norm/din-v-18599-9/942b0d0c-0d01-4a08-8625-395876dfb6b0) · [2025 publisher change note](https://www.dinmedia.de/de/vornorm/din-ts-18599-9/389788611)

Managed light run `20261213T033914423Z-33374-f3anah` passed two isolated tests of the recovered production generation and demand-cap functions. The existing seven fixtures were also reproduced using a separate SQLite month series and formula. Full native and served browser verification remain pending.

## Occupancy profile recovery

The 0054 private archive preserved the occupancy contract split and the report source while replication reverted several consumers. Run `20261213T034030041Z-34336-cftcac` verified the archived hashes and restored the exact module registration, report and compliance-test portions around the current cogeneration and PV code. The companion recovery carries the snapshot, zone diff, edit, SQLite and incremental provider owners. The incremental zone unit must observe building category because the report marks the profile unverified when applied to a residential building.

The new DE-31-OCCUPANCY route is grouped with building, zones and climate. The 2018 DIN V 18599-10 Annex A.9 lecture hall or auditorium profile uses an eight-to-eighteen daily window and 150 days, yielding 1,500 usage hours. Annex A.12 canteens use an eight-to-fifteen window and 250 days, yielding 1,750 hours. These figures represent occupancy duration. System operation and energy use are separate. The broader DE-10 remains open. [2018 publisher edition](https://www.dinmedia.de/de/vornorm/din-v-18599-10/293576742) · [Annex A.9 and A.12 previews](https://www.baunormenlexikon.de/norm/din-v-18599-10/ecf251bd-c128-46a5-8af5-722890af74a7)

- `20261213T034137643Z-35184-3gadzw` compiled the archived calculation source in isolation and independently verified both fixture totals in SQLite.
- `20261213T034203163Z-35530-8ihs9e` passed all 15 trace families with 31 DIN V 18599 rows.
- `20261213T034203158Z-35529-x2pno1` passed 10 overview and static route tests with 83 assertions. The 20 served route and workflow checks were skipped without a signed app origin.

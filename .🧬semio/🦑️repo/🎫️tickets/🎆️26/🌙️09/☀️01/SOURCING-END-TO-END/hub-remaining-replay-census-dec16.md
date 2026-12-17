# Remaining Historical Replay Census

At 19:00 UTC, a read-only q369692 event/index census selected historically published crate/key pairs in the requested IFC, GIS, presentation, CAD, Flow I/O and XLSX families with no q hit/miss/publish event since 18:00:55 UTC. It ranked their longest recorded prior miss durations. All 20 examined keys had **no current local entry variant**; no object-reference list was available to check. The first 15 were:

| Unit | Historical key prefix | Longest prior miss seconds | Local entry |
| --- | --- | ---: | --- |
| GIS gismap snapshot | `d7234c9b1676` | 1065 | absent |
| SEMIO presentation IO | `681f532e15f2` | 961 | absent |
| IFC4 entities 03 | `28eee220f71a` | 922 | absent |
| IFC4x3 entities 07 | `96af89a18d99` | 919 | absent |
| IFC4 entities 04 | `8b6fde63f986` | 918 | absent |
| IFC4x3 entities 04 | `f5b219b3f200` | 918 | absent |
| IFC4 entities 02 | `d84e8dd54a65` | 918 | absent |
| IFC4x3 entities 02 | `ceb3f20adfb9` | 917 | absent |
| IFC4 entities 07 | `2f165c771ceb` | 917 | absent |
| IFC4 entities 01 | `a005159e9bd6` | 917 | absent |
| IFC4x3 entities 08 | `5c73a9b9abfa` | 917 | absent |
| IFC4x3 entities 00 | `08a2db629e74` | 916 | absent |
| IFC4 entities 05 | `2273103a71e5` | 186 | absent |
| IFC4x3 entities 06 | `8fd603619653` | 94 | absent |
| GIS gismap config | `8e6c44af0091` | 76 | absent |

Additional sampled historical keys for IFC2x3 base, GIS gismap, Flow IO (`8ed6b22b1600`), CAD IO (`f89631b36082`) and XLSX snapshot model (`5e9bc443cde7`) were also absent. Presentation IO and CAD IO had been observed present after the earlier lane retirement; the cause of their later absence is not established by this census.

No cache event yet is not proof that Cargo has not already marked a unit fresh, nor that it will request the same key. Time-and-lane association is not a unique process identity, the live index can change during the read, remote availability was not checked, and object absence was not inferred. Historical miss duration includes queue and admission wait and cannot be summed into an ETA. This is a risk inventory, not a prediction of compilation, runtime or completion.

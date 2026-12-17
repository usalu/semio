# Sealed implementation cache budget repair

Managed capacity admission refused even a 128 MB command before its child started. The repository root had 24 GiB of declared capacity while counted area allowances totalled 26.203125 GiB. The shared policy had raised the sealed implementation area from 0.5 to 3 GiB. I kept that area allowance and raised the repository-wide envelope by the same 2.5 GiB. This preserves the 304 MiB margin between the declared root ceiling and the counted areas. The independent physical disk and machine-budget checks still govern writes.

- Live Bun's real ledger validator rejected the previous document in `20261217T082633790Z-58559-ialyd7`.
- SQLite JSON aggregation counted 32 repository areas totalling 28,135,391,232 bytes. It verified the new 28,454,158,336-byte ceiling in `20261217T082652316Z-58892-36s8ne`.
- The same live Bun validator accepted the new document and reported the exact root and implementation allowances in `20261217T082700979Z-59066-qmj87p`.
- Captured managed admission still refused before starting a 128 MB smoke check in `20261217T082813691Z-60340-zrzuaw`. The checkout policy repair is verified and the active captured path requires a coherent refreshed generation. The selected main, runtime, and utility manifests still contained the old ledger digest and shared the same capture timestamp. A bounded manifest comparison confirmed that each differed from the repaired live file in run 20261217T083106453Z-63504-i23quo. No pointer was edited and no extra rebuild was started for this check.

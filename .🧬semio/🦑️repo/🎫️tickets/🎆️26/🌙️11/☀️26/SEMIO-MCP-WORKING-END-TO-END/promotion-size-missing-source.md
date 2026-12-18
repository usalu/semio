# Promotion size source missing

The live `🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts` imports `publicationRungV1`, `publicationSizeV1`, `PublicationRulesV1` and `PublicationSizeV1` from `./📐️size/🟦️.ts`, which is currently absent. Searching the repository found no alternate definitions to rebind. Its remaining test `📐️size/🧪️tests/size.test.ts` also imports missing `size.json` and invokes missing `size.py`; these three absent siblings indicate an incomplete source unit, not an established alternate sizing owner.

The caller requires learned completed and stopped peaks, a machine-dependent cap, segmented sizing and timed publication rungs. An arbitrary replacement or removal of the import would alter admission governance. Restore the complete authored sizing unit and its fixture/oracle from its owner, then run its focused test and the promoter capacity tests. No production changes or builds were made in this investigation.

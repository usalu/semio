# 📋️ Baseline: whole Cargo requests to workers, 26 December 04:30Z to 27 December 04:30Z

Source: run records of the hub only; requests started on workers are not in it. Repeat from the checkout root with `python3 "<ticket 26/12/27/RAISE-DEMAND...>/fleet-cargo-outcomes.py" [end UTC] [hours]`.

73 requests, 39 jobs (one job is often tried on several workers). Exactly one delivered a verdict (a real compile error, g1-m11, 816 s); none ended with exit 0.
The requests came in bursts: 26 December 04:34Z to 07:02Z and 15:01Z to 15:03Z. So the table shows the state of the workers at those times, not over the whole day.

| Requests | Reason | Workers |
| --- | --- | --- |
| 29 | no cargo capability | g1-m07: 10, g1-m15: 10, g1-m21: 9 |
| 10 | stage-held | g1-m17: 5, g1-m22: 5 |
| 8 | memory | g1-m16: 3, g1-m11: 2, g1-m18: 1, g1-m20: 1, g1-m02: 1 |
| 6 | working in a stage | g1-m20: 4, g1-m08: 1, g1-m11: 1 |
| 3 | replica catching up | g1-m08: 3 |
| 3 | promoting | g1-m11: 2, g1-m21: 1 |
| 2 | replica behind | g1-m16: 2 |
| 2 | cancelled | g1-m18: 1, g1-m11: 1 |
| 2 | source not accepted | g1-m11: 2 |
| 2 | not registered | g1-m03: 1, g1-m08: 1 |
| 1 | VERDICT exit 1 | g1-m11: 1 |
| 1 | operation catalogue differs | any: 1 |
| 1 | not serving | g1-m11: 1 |
| 1 | replica cut | g1-m16: 1 |
| 1 | time limit | g1-m11: 1 |
| 1 | disk full on the worker | g1-m11: 1 |

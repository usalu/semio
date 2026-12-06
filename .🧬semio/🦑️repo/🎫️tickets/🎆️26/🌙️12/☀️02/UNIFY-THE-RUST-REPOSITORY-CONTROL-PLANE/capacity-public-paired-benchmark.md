# Public capacity paired measurement

On 2026-12-05, the same frozen CLI SHA `9ba57c97d46bdf07adc6db843d57472a8cfa997d9f006f21969d49856c03bb6e` ran `repo capacity run --memory=64 --cpu=1 -- <same repo> --version` from one empty private cwd. Recognized native and unmarked retained stores had separate private ordinary schedulers and physical ledgers; the actual ledger initializer SHA was `4b16b88508e3d4bbed9461ea767915b9b6c2b8d0fb6b7480fd2d104798d7ccb9`. Each language had fresh stores, six sequential alternating pairs, matching version stdout, exit zero and no remaining grant. First means first process against its fresh stores, not a cold OS cache; five subsequent samples form warm medians and ranges.

| Language | Store | First ms | Warm median ms | Warm range ms |
| --- | --- | ---: | ---: | ---: |
| en | native | 1,489.43 | 1,445.93 | 1,329.10–3,000.68 |
| en | retained | 954.84 | 926.46 | 852.90–1,020.19 |
| de | native | 1,322.40 | 1,412.23 | 1,197.93–1,858.15 |
| de | retained | 1,890.47 | 1,642.70 | 673.15–3,540.37 |

Across ten warm samples per mode, the retained script profile `tool.capacity` span median was 1,046.75 ms native (range 1,034.9–2,565.8) versus 556.3 ms retained (529.9–3,043.7). `door.light-load` medians were 160.25 and 167.85 ms; `door.runtime` medians 9.45 and 8.95 ms. These are inclusive spans, not independent sums, and `tool.capacity` includes scheduler, admission and child; the private native worker did not flush its own profile in this candidate, so the data does not isolate a particular native subphase or prove a cause. CLI dispatch profile rows include both launcher and version child. Other host workloads and substantial variability make the apparent differences descriptive of these samples only. This candidate runs the live retained TypeScript front door; its source closure was not sealed or hash-stamped for this run, so it is not a controlled comparison of two immutable source cuts.

Rerun `repo --lang=en tools exec --light python -- <ticket>/benchmark-capacity-public.py <frozen-cli> <ledger-initializer>`. Per-run profile rows and wall times are in `🗑️generated/routes/capacity-public-benchmark.json`.

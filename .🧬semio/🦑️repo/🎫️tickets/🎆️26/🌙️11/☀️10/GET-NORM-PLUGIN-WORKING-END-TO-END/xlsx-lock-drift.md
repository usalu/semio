# XLSX lock drift

`repo limits` reported one XLSX aggregate lock discrepancy: `semio-framework-value-native-owned` declares `semio-framework-value-shared-utf8`, but the XLSX lock omits that edge. Both packages already exist at 0.1.0; the UTF8 package and its transitive dependencies are already locked. Adding only the missing local edge changes no external package, version, checksum, or dependency.

The same missing edge appears in Framework and Hub locks. Framework had no other reported drift; Hub had 38 additional reported differences across independently changing packages. No live lock was modified during this investigation.

Evidence: `repo limits` runs 20261227T105751742Z-8380-6efhfb and 20261227T105803106Z-8503-8gs2th; local package comparison run 20261227T105815147Z-8672-kuflmy.

# Graph Headroom Readmission

Play run `20261208T125835407Z-2409-2ievlo` observed graph slice loads of 5781 MB and 5901 MB against repeated 5054 MB grants. The host ceiling was 6553 MB. The cut guard compared each measurement with a 15% desired margin against the ceiling, so it treated both measurements as unfundable although the measurements themselves fit; a predicted smaller wave then admitted the same undersized grant. The cut message incorrectly promised a measured-need booking.

The guard now cuts for a host ceiling only when the measured footprint itself exceeds it. A worker above its grant whose desired margin exceeds the ceiling is readmitted at the capped measured floor, even when it is below the ordinary over-grant threshold. Explicitly unfundable cuts retain their existing bounded smaller-wave and run-alone paths. The English and German cut messages identify the next booking as an estimate.

The neutral fixture records both measured values and the prior 5054 MB grant. In pre-fix run `20261208T134610131Z-73940-2z01q2`, the new case failed its 6553 MB floor while the ten existing tests passed. Post-fix run `20261208T134841737Z-77954-0wgdon` passed all 11 tests and 114 assertions, including the bounded cut and run-alone cases. The source inputs remained unchanged during that run.

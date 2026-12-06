# Dashboard first-frame tail

## Measurement boundary

The 530.417 ms sample in the retained-Fleet receipt is launch to the first visible **New task** label. The clock starts before pseudo-terminal allocation and process spawn. The reader thread processes bytes with vt100 and notifies the measuring thread, whose screen predicate ends the interval. Any earlier preference progress and its Escape control lie outside the label predicate. The test sends its first key only after the retained Tasks frame appears. This interval includes host process startup and scheduling on both sides of the PTY, terminal setup, preference resolution, and first-frame render and presentation.

The delay occurred in the very first English launch of the 12-pair series. Retained Tasks rendered at 577.065 ms, a further 46.647 ms against a 48.734 ms English median for that interval. First Fleet took 85.577 ms. The two Tasks navigation timings were 22.854 and 21.001 ms, and the launcher chord took 0.491 ms. The German launch from that same run took 12.626 ms. The first English and second English samples recorded the same one-minute load average while their first frames differed by about 520 ms. The archived results establish a launch-to-first-frame tail and leave the cause unassigned. [Retained-Fleet receipt](🗑️generated/routes/dashboard-session-page-final-fleet.json)

## Native startup order

Terminal entry configures raw mode and writes the initial control sequence without waiting for a terminal reply. Preference replay already runs on a worker and shows a cancellable progress screen after its short grace period. The first useful frame constructs the empty Tasks dashboard. Daemon attachment begins in the loop after presentation. Inventory was the one worker explicitly launched before initial rendering. It can read its catalogue and snapshot, walk project sources and project the launcher. Its start now follows the first successful terminal presentation. The implementation therefore removes that worker's competition from the initial render interval. The first loop iteration refreshes progress and cancellation controls as soon as the job is registered, even if the worker has yet to publish an event. The new terminal-law test checks discovery on successful presentation and suppression on failed presentation.

## Independent phase probe

The ticket's Unix PTY probe separates observed PTY setup, process spawn, arrival of the alternate-screen control sequence, and arrival of the localized interactive label. Its deliberately small fixture excludes the retained 384-worker and 128-task payload. Three baseline launches per locale on development standalone f240197df7ac gave English total first-frame median/max 25.301/34.659 ms and German 18.730/21.099 ms. Median terminal-setup-to-label times were 9.757 and 9.839 ms. The 530 ms tail did not occur in these six launches. This external timing cannot isolate Rust CPU from the scheduler or PTY delivery within an interval. [Phase probe](inspect-dashboard-startup.py)

A repeat with a prestarted private daemon completed 24 launches per locale on the same baseline. English total median/max were 17.485/38.474 ms and German 17.774/62.431 ms. The slowest German launch spent 40.051 ms opening and sizing the PTY, before process spawn. This demonstrates that external setup can dominate an occasional observation in the diagnostic fixture. It leaves the original retained-Fleet tail unassigned. [Warm baseline samples](🗑️generated/dashboard-startup-old-warm.json)

## Verification and paired comparison

The final native terminal-law build passed 126 tests with one existing test ignored. The standalone development candidate SHA-256 is `e710fe941fd24e19c79bf990886c71ba8349f564bc18f56a26cf515a8097bb46`. The alternating warm-daemon comparison completed 12 runs per language and executable.

| Phase in milliseconds | EN baseline median / max | EN candidate median / max | DE baseline median / max | DE candidate median / max |
| --- | ---: | ---: | ---: | ---: |
| PTY controller start to first label | 18.307 / 49.549 | 18.812 / 29.262 | 18.818 / 29.542 | 18.626 / 24.498 |
| Terminal setup marker to first label | 10.160 / 11.809 | 10.143 / 18.417 | 10.413 / 19.748 | 9.627 / 15.332 |

Total medians stayed within 0.506 ms of the baseline. The maximum baseline English run spent 30.602 ms allocating and sizing the PTY. The warm, small workspace and observed variability leave the effect on overall startup speed unquantified. [Paired startup samples](🗑️generated/dashboard-startup-paired.json)

## Retained Fleet comparison

Both actors completed three alternating bilingual runs with the original 384-worker and 128-task fixture. The independent portable-pty and vt100 driver verified navigation, launch, real fixture output, filtering and the exact Stop receipt. All 11 fixture materials, four linked test libraries, the compiler, Bun and the historical Repo matched their recorded SHA-256 values before and after the replay. The newly compiled driver from those inputs was `3840a5787e4762eea3659f7906dab230571b09718543f907be2b937f0a62f09f`. One-minute load was 27.52–29.57 across the six paired executions.

| Metric in milliseconds | EN baseline | EN candidate | DE baseline | DE candidate |
| --- | ---: | ---: | ---: | ---: |
| First useful frame, median / max | 33.68 / 66.39 | 60.69 / 60.95 | 20.80 / 36.63 | 108.12 / 109.16 |
| Maintained keyboard operations, max | 47.63 | 64.18 | 43.76 | 69.67 |

The loaded candidate recorded higher first-frame medians in this pairing. Its keyboard observations remained within the maintained 125 ms bound. These three samples per language compare distinct development builds under shared load and leave the effect of this individual source change unquantified. The deterministic law establishes the startup ordering. The original 530 ms tail did not recur in the controlled samples. [Paired retained probes](🗑️generated/dashboard-startup-retained.json)

## Later recurrence

A later retained-journey comparison recorded first useful frames of 398.851 ms on the first-paint baseline and 609.603 ms on the Fleet framing candidate, both on their first English launch. The corresponding retained Tasks frames followed 65.504 ms and 42.678 ms later. In those runs the largest measured navigation action took 17.828 ms and 20.457 ms, respectively. The same kind of pre-input delay can therefore recur after the discovery ordering change. The retained journey records the combined launch and first-label interval, leaving attribution within it open. [Later paired probes](🗑️generated/dashboard-fleet-copy-paired.json)

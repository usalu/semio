# Puzzle Graph Queue Observation

The existing host service's own log showed inference advancing from 25 to 39 of 619 projects while Puzzle waited behind it. The service repeatedly reported approximately 1,016–1,025 MB graph headroom, below a project estimate, and reduced inference to one project at a time. Its slice child PID 78457 had accumulated 7 minutes 24 seconds of CPU in 8 minutes 10 seconds elapsed. Capacity reported the graph-plan grant at 4,739 MB reserved and 3,204 MB observed; host pressure was warn and the warden was critical. This is evidence of slow active work under pressure, not a proven deadlock or repeated failure of this particular slice. Prior warden counters included two cancellations.

The `repo service host status` query itself went through source admission and its Bun evaluator was cancelled by the warden as unadmitted during this observation. Only that diagnostic command was stopped; the service and other owners were not touched. No supported operation was found that advances the already waiting Puzzle request without replacing it or changing another owner's work. No build was started.

At 22:54 CET the same slice worker, PID 78457, had reached 530 of 619 projects and accumulated 11 minutes 25 seconds of CPU since it started. The worker was temporarily stopped at the instant of the process sample, with a live parent and host service. For low-cost rechecks, the existing service log can be located from the parent daemon’s stdout file descriptor and read from its tail. No new graph request is needed.

The next observed host-service phase requested graph-plan growth from 4,739 MB to 6,323 MB. It then reported a memo miss with 262 changed inputs, a sibling seed and 561 vouched owners, and entered a 620-project inference pass. The Puzzle request continued to report one load ahead during that transition. The service output establishes a fresh inference pass, while the originating request and completion of the preceding slice remain unconfirmed.

Worker 78457 eventually finished all 620 project inferences and all 3,271 input closures. The host log shows sealing and publishing at 6,560–7,354 MB, then a terminal `slice-exit` with `SIGKILL`, 9,273 MB observed tree peak and 4,739 MB granted. The warm Puzzle producer stayed live. Its queue message changed from one load ahead to the warden holding replacement worker startup at memory danger. Publication success for the killed worker was not established.

After approximately 84 minutes queued, the same Puzzle retry reported an active graph slice in file inventory attempt 1 (12 distinct source observations, 0 of 600 owners at the first check). The existing producer invocation stayed live through the admission change. Puzzle compilation and publication remain pending.

The same warm Puzzle retry then passed graph planning and entered source admission and owner-custody validation. This is the first handoff past the graph queue for this retry. Its Cargo and Wasm publication outcomes are still pending.

After graph and initial source admission, the warm retry exited 1 before Cargo. The catalog taxonomy validator rejected `generatorContracts["framework-manifest"].inputPatterns` as not unique and lexically ordered. The command also reported 310 changes among 175,588 admitted files, beginning with `Cargo.lock`. The agent is checking the current taxonomy source for the originating error before any retry.

A concurrent edit restored framework-manifest input pattern order in the live taxonomy. The newly added manifest-order regression exercised the actual taxonomy validator and an independent SQLite binary-order check, passing one test and two assertions. The exact canonical Puzzle producer was started against the corrected tree after the earlier invocation exited; its new log reports consistent source snapshot capture.

The corrected-tree invocation passed the outer graph and replayed the native owner journal. It then entered the declared native owner command and `wasm` script. This is past the preceding taxonomy failure. Actual Cargo output and browser artifact publication are pending.

The corrected canonical attempt admitted all 1,297 source units and started Cargo compilation for the Puzzle browser Wasm package. This is the first actual compilation after the document-media and taxonomy corrections. Browser package publication is pending.

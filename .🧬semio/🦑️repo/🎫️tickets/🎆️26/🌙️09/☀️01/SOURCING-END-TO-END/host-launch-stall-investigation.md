# Host Launch Stall Investigation

The failed candidate `1a89cff78423` logged access proof at 2026-12-10 02:01:57 UTC, then only wrapper heartbeats until cancellation 600 seconds later. The previous `boot-phase` instrumentation is in the workspace service, whereas this candidate uses `runHostForegroundV1` and `createHostServiceV1`. Thus the lack of boot events does not identify a graph load, nor prove an idle event loop. There are no host startup step markers between access proof and readiness. The killed service cannot now be sampled; its PID 48059 and starter PID 46161 are gone.

At 02:23 UTC `repo service host status --language=en` reported host PID 91703 live, one in-flight request, and code `e5de9da1c6d9`, with its log showing active input closure expansion. This is a different implementation and workspace from the failed retained candidate and does not prove that the candidate can start. Do not retry the failed candidate as a proven fix. A reproduction needs live process sampling and host startup phase markers to distinguish synchronous initialization, key setup, listen, descriptor publication, and process identity reads. No cause-specific change is justified by the retained evidence alone.

## Host Startup Instrumentation

Host startup records schema-defined phases for construction, private directory, key, listener, descriptor, timer setup and readiness. During asynchronous startup, periodic CPU observations use the existing client progress policy: phase change or measured CPU advance counts, idle heartbeats do not. The client reports the latest host phase in timeout diagnostics even when wrapper heartbeats continue to name `source.served`. The emitted stage identifies a blocking operation; it does not by itself prove why the operation blocks or fix the original unknown cause. A retained launch already captured before this change cannot include it.

## Launcher And Overlay

At 02:25 UTC launcher PID 79048 was preparing component artifacts: its hub synchronize had ended and a windows component synchronize was active. No `playground:run-source` process was observed then. `/Users/ueli/.lv` was owned by root:wheel while `/Users/ueli/.lv.asif` was owned by ueli:staff. Repo's existing fallback places overlays on the boot volume; it requires no shared mount changes. No mount, cache, or process was modified during this investigation.

## Validation

The start-identity suite passed 9 tests, including the host-listen stall phase under repeated wrapper heartbeats. The host suite passed the new schema-validated ordered phase test and 41 other tests, but failed an existing spawn fixture that omitted its runtime exit-log directory. The fixture now supplies the required `exits` and `tag`; the host suite rerun is in progress.

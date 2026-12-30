# Energy editor native test admission

The three existing portable EPW capture laws now run from the `portable_weather_law` integration target, using the public editor and the shared artifact-app test facade. Their original test bodies, including archive reload, refusal, and cancellation, are retained. The unit index no longer includes those tests a second time.

The light source preflight still fails for the editor library test closure: 403,063 bytes, 5,592 active lines, and 28 files against limits of 262,144 bytes, 4,000 lines, and 32 files. The remaining suites share private reducer and editor helpers; moving them requires further extraction or explicit test facades. No native compile was run because other native tasks are active. The new integration target therefore still needs compilation and execution.

The existing two-zone central-air import and validation test was moved to the already-mounted authoring integration target; its fixture path was verified. The preflight counts above precede this small additional move.

The portable-weather integration target passed its source preflight with 10,177 authored bytes in two files and 1,611,228 embedded fixture bytes, run `20261228T084920997Z-47764-z45vgz`. The authoring target passed with 2,725 authored and 21,375 fixture bytes, run `20261228T084920997Z-47765-0e5baa`. The native portable-weather test run `20261228T084143913Z-26782-8ojf32` still awaits a 2,112 MB grant.

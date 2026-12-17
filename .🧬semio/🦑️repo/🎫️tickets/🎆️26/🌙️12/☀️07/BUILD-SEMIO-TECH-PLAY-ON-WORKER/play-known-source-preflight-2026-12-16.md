# Play Known Source Preflight

`check-play-known-source.py ROOT` checks eight exact previously diagnosed source seams without starting a build or touching a cache. It uses structural source checks and is not a compiler or dependency-closure proof. Receipt checks apply when the backend calls that API.

Live run 20261216T141108198Z-42786-99p5nf passed all eight checks. The then-sealed bd247 lane at `/Users/ueli/.l/3f08/s/source-bf30dda1` passed the seven other checks and failed only the expected missing receipt store export/method in run 20261216T141108189Z-42784-i0smk9. Earlier runs had an incorrect profile lookup; the script was corrected to read the `owners` map before these final results.

Fresh sealed `bf8f4c25c0dc` passed all eight guards in `20261216T141144244Z-43358-bbi4dh`. The real backend import also passed in the same cut (`20261216T141144211Z-43360-6unyt1`). The new release run was already active. These checks cover known structural regressions and module linkage. Full compilation and publication remain pending.

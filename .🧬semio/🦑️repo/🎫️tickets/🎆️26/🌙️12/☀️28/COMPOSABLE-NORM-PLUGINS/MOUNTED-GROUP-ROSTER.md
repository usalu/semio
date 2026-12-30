# Mounted group roster and bootstrap readiness

The browser and WGPU checks now require every mounted group to match the authored owner list. Previously, a group that retained its designated anchor could pass with another owner missing or an unrelated provider tagged into it. The focused regression reproduced that behavior in `20261229T143343538Z-70201-c7q37h` and now covers both omissions and extra members.

An independent SQLite join verified that the mounted group roster matches the authored tags for all 19 Norm and stdio owners in `20261229T144009822Z-1363-ag6lqo`.

The mounted check preflights the declared group selection before starting the private Hub build. Bootstrap now finds the selected component owners in the source section of the catalogue rather than requiring deployment rows. It still validates each committed JSON and Pack pair and its actual execution protocol. An isolated source-only catalogue vector with the existing Norm energy descriptor failed on the old lookup in `20261229T143716462Z-87292-f3w4t4` and passed with the full nine-case scope, descriptor, and native capture suite in `20261229T143749597Z-89926-9jb51y`.

The live preflight in `20261229T143757770Z-90657-v09ooj` accepted all six Norm providers. It identified a JSON and Pack mismatch for Animate in the video group and an unsupported protocol in the stdio root descriptor. Those diagnoses replace the misleading missing-registry error. The authored stdio roster contains 13 owners. The video and documents owners currently lack both committed descriptor forms, and the audio owner still carries its old mixed audio and video metadata. Current released guest describes and publication are needed to verify the broader stdio groups.

[Stdio descriptor inventory](STDIO-DESCRIPTOR-AUDIT.md)

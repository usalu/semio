# Capacity grant publication

R14 waited for capacity and failed before Cargo when `writeGrantV1` received no publication options. The live gate was concurrently corrected: ordinary admission and exact admission now await publication with the actual control signal and a ledger custody fence check; the handover caller also supplies both. A grant is not offered to its body until publication completes.

A real small live-code `repo capacity run --memory=64 --cpu=1` admitted 64 MB and its child observed the actual host capacity grant, exiting successfully. The focused Windows sharing-violation publication test is platform-skipped on this macOS host. No production edit, Cargo or process signal was made in this investigation. The smoke does not prove every concurrent or Windows path; a fresh Stdio run is needed.

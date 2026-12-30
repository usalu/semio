# Descriptor SIGTERM incident (13:49 UTC)

The `browser-descriptors-retained-command-fixed.log` records the owner PID 34463 receiving SIGTERM with sender unknown, parent Codex PID 48389. The later messages naming PID 34463 as sender concern its owned `cargo:planning-capture` children 51279, 51434 and 51436 being cancelled; they are cleanup after the owner signal and do not identify the original sender. The log reports normal SIGTERM cancellation and lease release. It does not show a watchdog idle timeout or a Warden kill reason for the owner.

A bounded read of the host log updated since 13:45 found no PID 34463 or termination entry; that log belongs to an unrelated continuing source service. The host-service exit journal has no 13:49 event for this PID (its last entry is an unrelated earlier service supersession). A contemporaneous read of compiler-image free space reported 3.63 GiB at 13:49:36 (`20261227T134936879Z-53283-i889ut`), but pressure is not proof of who sent a signal. No authoritative repository controller event attributing the owner SIGTERM was found in the bounded evidence.

Inspection runs `20261227T135027956Z-55890-m77zir`, `20261227T135043298Z-56432-d4wcyd`, and `20261227T135101954Z-57144-37czx7`. No process, lease, or policy was changed.

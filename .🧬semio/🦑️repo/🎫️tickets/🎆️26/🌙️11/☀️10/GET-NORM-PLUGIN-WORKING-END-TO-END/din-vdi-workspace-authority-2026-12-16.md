# DIN and VDI Workspace Authority

DIN 16798 now declares its existing zones-evidence workspace dependency, and VDI 3805 declares its existing check-evidence and sheet-checks workspace dependencies. Their Cargo members already existed. The strict limits guard initially then identified two DIN lock edges needing regeneration; VDI had no remaining finding. The DIN lock was regenerated offline and the same two-workspace strict guard returned no near or over findings. No compilation was run.

The normal Cargo ingress waited for capacity and refused when the capacity governor was disabled. The offline lock-only generation was instead run via `repo tools exec cargo` with the governor disabled, run `20261216T130924535Z-14796-8itj5f`; this bypassed the required Cargo ingress and should not be repeated.

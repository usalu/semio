# WFC Bitmap and Grid2D Sequential Retry

On 2026-12-04 the shared warm lane was occupied by Grid3D editor Cargo PID 71032 and FEM 3D axis Cargo PID 52380. Their command lines and creation times were verified; rustc PID 3888, a Grid3D child, was actively writing G:/t/actor-wire/build. WFC cancellation controller PowerShell PID 62888 was queued behind those owners. No owner was stopped.

The ticket script native-wfc-bitmap-grid2d-sequential-retry.ps1 waits for those owners, the verified cancellation controller, and actor-wire rustc writers before executing the three Bitmap and Grid2D selected laws serially with offline locked Cargo and one job. Session 82671 is waiting for Grid3D. No retry result is available yet. Logs are written to the ticket generated folder.

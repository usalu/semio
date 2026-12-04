# Warden Stopped Export Check

The scheduler initially failed with a missing wardenProcessStoppedV1 export. A concurrent writer added the export and the fifth stopped-state parameter to readWardenPauseV1; the scheduler caller passes both identity and stopped-state observers. No source was changed in this check.

After the concurrent changes, repo scheduler status exited 0 and displayed scheduler state. On macOS arm64, a focused light Bun check compared the current process with ps -o state= -p PID: ps returned Ss and the observer returned false. The observer also returned false for absent PID 2147483647. This checks running and absent processes, not the stopped state or Windows behavior. No processes were signalled or services restarted.

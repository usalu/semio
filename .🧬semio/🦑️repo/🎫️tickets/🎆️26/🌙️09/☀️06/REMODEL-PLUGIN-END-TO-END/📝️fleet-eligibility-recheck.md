# Fleet eligibility recheck

Read-only status on 2027-01-01 for snapshot 360d3b0208911d9848c592e58132894911169b1efc3134c82e7b88fef5061e54. Remote execution status reports gRPC Unauthorized, no capabilities or execution, and no resolved token. Fleet hosts reports the scheduler source HTTP 401; why-not-ready exits 2 because the fleet store could not be read. Remote-cache status reports Invalid remote-cache observation. These results do not prove the snapshot is accessible or eligible remotely.

Host telemetry reports 10 free, 7 busy, 4 offline, 1 stale and 1 unknown; those labels are not execution admission. The separate local scheduler status is not evidence that the remote scheduler authenticated this client. No authenticated faster compiler route is established; neither snapshot-specific remote access nor performance was verified. No build, grant, service start or authentication change was performed.

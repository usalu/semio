# Repo MCP Install Activity

At 22:21 UTC, Cargo PID 20673 was a descendant of the 2,048 MB `repo-mcp install` owner 12858 through PIDs 14604, 14594, 14567 and 14535. Its higher ancestry ran through 12081, 12035, 11988, 11720 and 11568 to detached PID 11567, parented by launchd. The latter shell chain executes the repo-owned `🔩️native/🥾️bootstrap/🐚️.sh`. This establishes the bootstrap path but not its original requester or whether that requester still needs the result.

Cargo was newly started, had a fresh child, and process 14604 showed 11.8% CPU in a point sample while 12858 showed 4%. The process tree is doing work; detachment and sleeping parents do not prove abandonment. No payload, credentials, signals, cancellation, build or service startup was involved in this observation.

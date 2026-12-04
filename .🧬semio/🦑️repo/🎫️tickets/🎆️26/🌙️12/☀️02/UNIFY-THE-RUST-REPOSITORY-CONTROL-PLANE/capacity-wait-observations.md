# Capacity wait observations

The public capacity command now validates broker records against the shared wait schema, verifies that each filename belongs to the declared process, and reads only fresh records from live brokers. A read leaves the publication in place. Previously a malformed JSON value could terminate the command, and a status reader could unlink a new publication after observing an older one. A producer clears its own file when its queue empties. A crashed producer can leave a stale file, which status ignores.

The Bun suite passed five tests with 28 assertions, including independent Ajv validation and a producer replacing its publication during a status query. On macOS, the installed public command read a private capacity directory containing a live queue and a second file containing JSON null. JSON status returned the live PID, German text named the waiting unit, both invocations returned zero, and the malformed publication remained in place.

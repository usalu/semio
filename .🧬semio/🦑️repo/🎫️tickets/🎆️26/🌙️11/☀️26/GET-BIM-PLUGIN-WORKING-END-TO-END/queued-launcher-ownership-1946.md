# Queued launcher ownership, 19:46

`repo doctor --only=processes --facts` identifies PID 93356 as `repo capacity run --memory=1280 --cpu=1` for the ticket handoff, and PID 93359 as its direct child, executing scheduled capacity run with the same arguments. Capacity status identifies PID 93359 as waiter `683123ae8e7b2f55d55c1a6c6e10d039`, requesting the 512 MB startup grant; the intended retained command is 1280 MB, one CPU. The observed status lists no running grant for either PID. Doctor reports memory as the wait reason.

This ties the queued request to the named launcher; it does not prove any future admission or source validity. The terminal PID was not needed for this direct parent-child proof. No priority, cancellation or process state was changed.

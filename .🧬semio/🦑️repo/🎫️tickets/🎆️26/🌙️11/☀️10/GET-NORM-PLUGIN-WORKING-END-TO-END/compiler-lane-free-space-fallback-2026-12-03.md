# Compiler lane selection after a writable-space refusal

The model-only prototype refresh selected the existing Norm and Structural compiler lane, then grew its shard to the configured cap. The actual writable volume still had 25,917 MiB free against the requested 30,720 MiB. The pool released the claim and returned the error even though another eligible lane could have satisfied the request.

The pool now handles a reused lane's measured shortage like a reused lane's disk-full entry. It releases the claim, excludes that lane from the current acquisition, and reruns the ordinary picker. The next candidate still goes through image commitments, pruning, actual mounted-volume measurement and owner custody. A shortfall on a newly admitted lane ends the attempt.

The new regression failed on the old acquisition and passed after the change. It uses the neutral full-lane corpus with a SQLite oracle. The pool claim, pool planning and real-image policy files passed 39 tests and 4,380 assertions, including the impossible-minimum refusal and claim-release checks. The production prototype retry was then superseded before Cargo by the guest-fix build. The focused result covers selection. The new source still needs complete release and prototype publication.

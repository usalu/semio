# Volume Policy Repair

After the live disk-watermark continued to import the absent policy and read-only checks found it missing on g1-server and three workers, the indexed policy was restored locally. The operation, once admitted to machine capacity, rechecked g1-server immediately before writing, required the server's read result to say `missing`, parsed the current index content and checked its version and required fields, then created the local path with exclusive `wx` mode. It exited 0. An existing local file or a non-missing server response would have refused the write.

This establishes the guarded local creation, not successful fleet publication or readiness. A subsequent server read and index comparison were still running at the last observation; `why-not-ready` still reported `loop-failed`. The policy's current indexed content was used without modifying Git.

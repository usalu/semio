# Directory Existing Recovery

The installer refusal `a455526b` came from the directory backend rejecting every existing-only recovery request. It now routes `mounted` and `maintenance` to the canonical existing fixed owner after checking the host, original control and mode. That owner requires an active published partition, validates its receipt and mapping, and refuses absent partitions without birth or implicit repair. Unlike a mounted image, a directory has no attach operation between the modes.

The focused dispatch test `20261217T014155849Z-31213-kyof3l` passed 1 test and 23 assertions, using the actual backend function and an independent SQLite decision oracle. The existing real scratch test run `20261217T014016506Z-29059-d9yi0y` failed before dispatch: its original setup lacked `process.owned-execution.original-captured-runtime-entry-provider-required`; it is not evidence of an end-to-end pass. An attempted second test in that file also violated its one-time process-birth ownership and was removed.

The fixed owner currently uses queued shared lease admission. The platform mounted-image documentation mentions nonwaiting behavior, but the fixed existing owner does not establish that property. The repair did not alter lease admission; independent end-to-end recovery and a decision on any nonwaiting directory contract remain needed.

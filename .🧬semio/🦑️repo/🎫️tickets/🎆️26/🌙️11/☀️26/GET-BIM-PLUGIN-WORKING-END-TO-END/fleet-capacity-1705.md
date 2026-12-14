# Fleet And Capacity Census At 17:05 UTC

The 17:04:55 UTC worker census reported 0 ready, 1 working, 7 silent, 10 offline and 1 absent. Its worker reader also reported a five-second timeout and incomplete results, so the census does not prove that no worker exists.

At 17:05, statfs reported 1,634,115,584 bytes available on the checkout volume, below the previously observed 14,495,514,624-byte guard, and 118,478,295,040 bytes available on the semio-store volume. The g1-m15 retired marker still reports stale-base-write. These reads did not establish a new eligible current artifact. No build was launched.

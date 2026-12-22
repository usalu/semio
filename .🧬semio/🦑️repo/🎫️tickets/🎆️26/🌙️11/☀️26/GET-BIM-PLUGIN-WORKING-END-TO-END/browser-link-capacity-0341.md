# Final guest link capacity, 03:41 UTC

Read-only repo capacity status sampled 03:41:12 UTC. Browser PID 47191 requested 2,288 MB of `cargo-growth` inheriting the existing 2,048 MB browser reservation, as a batch request. The queue reported 1,758 MB short at that moment; this value varies with live measurements and scheduling. The host sample reported 7,082 MB available, normal pressure and 459 MB swap used. Raw available is not schedulable spare.

The same status showed the current session’s installer PID 44474 in `repo-mcp:install`, a 1,410 MB reservation and 1,722 MB observed, and four separate `root:dev mcp stdio` service grants of 1,024 MB each in session `.aci5s97j2g`. Three older interactive catalog requests each ask 1,792 MB. The queue gives its own forecast and blocker ordering; those are not guarantees of admission time. An installer release alone is not demonstrated to make the browser request fit, and releasing unrelated services or touching their queues would affect another owner.

The supported safe path is the existing owner’s normal fair admission while real work settles, with floors unchanged. No supported externally issued priority promotion, live reservation shrink or bypass for this particular inherited request was established. No process, grant, queue, checkpoint or owner data was changed.

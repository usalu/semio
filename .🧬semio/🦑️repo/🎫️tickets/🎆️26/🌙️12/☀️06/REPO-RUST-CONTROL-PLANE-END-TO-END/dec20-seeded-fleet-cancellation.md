# Seeded Fleet Read Cancellation

The seeded fleet adapter now passes the install caller's existing signal to the underlying action-result and blob fallbacks. An already-aborted call returns the same result as the default client before reading or consuming a local seed. The underlying default HTTP pool propagates the request deadline through body reading, destroys the request and response on abort, and releases its pool permit. Install joins the parallel blob reads and checks the signal before writing entries or CAS objects.

The fleet pipeline fixture holds real loopback response bodies open after sending the first byte. Its neutral vectors exercise a blocked action result and two concurrent blocked blobs. In both cases the default client with a cold seed returns the cancelled install as a fault, the fixture observes a socket close for each held body and no retry, and the installer writes neither its entry nor any of its packed objects. A control on the same transport installs the valid artifact. An already-aborted call with a populated seed leaves the blob and usage log untouched and makes no HTTP request.

- The new fixture reproduced the absent signal propagation before the patch in Repo run `20261220T151630280Z-58211-5c307t`.
- Repo-gated Bun pipeline, seed, adopt and deadline suites passed 19 tests and 33,240 assertions in `20261220T151746859Z-59613-me2uje`.
- The ticket's `fleet-cancel-oracle.py` used Python's independent `http.client` and socket shutdown against a real loopback server and produced both neutral outcomes in Repo run `20261220T151715257Z-59006-iyozn6`. Run with `repo tools exec --light python -- <oracle-file> <cancel.json>`, using the fixture beside the fleet pipeline test.

This result covers the default client and cancellation before install commit. A seed read or synchronous store commit already completed before cancellation stays committed. The wider recheck still has its fleet slot-registration and exact local-input restore boundaries. No admission race, claim/release, deployment or native build was involved.

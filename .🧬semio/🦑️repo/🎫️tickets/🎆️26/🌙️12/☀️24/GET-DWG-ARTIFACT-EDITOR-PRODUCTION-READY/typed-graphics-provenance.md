# 🖼️ Typed proxy graphic provenance

Typed entity graphics remain fail-closed. A graphic may depend on entity geometry, linked vertices, dimension picture blocks, styles, referenced blocks and other objects. Snapshots expose mutable entities and relationships, so invalidating only editor commands cannot guarantee that an unchanged byte payload is still current. A safe save must compare a source-version-aware dependency snapshot or conservatively reject all potentially affected graphics; direct model mutation and linked-object edits must be included. A foreign-version graphic cannot be emitted into the AC1024 writer without establishing compatibility.

The schema, JSON, GraphQL, protobuf, TypeScript, SQLite projection and reconstruction all require a single representation. Opaque entities already have separate graphic ownership. The model must retain the distinction between absent and present empty graphics and resolve opaque ownership before an implementation can replace the existing missing-content guard.

No typed preservation implementation was added in this pass. The existing guard remains intact. Focused guard tests were requested through repo test-rust; the requests remained queued and were cancelled; no test result is available.

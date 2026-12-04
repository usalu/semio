# Fleet CAS Upload Diagnostic

The Linux BIM regression request selected a fleet route and failed during upload at the content store with HTTP 507. Its observed free space was equal to its hard reserve. The remote operation classified the refusal as `unavailable` and prefixed it with a worker-selection error. An actual worker call did not occur.

The remote operation now maps the content client's typed HTTP 507 error to the declared bilingual `fleet-store-full` fault, retaining the bounded server detail with the reserve and free space. A request aborted by its caller still returns cancellation. This leaves storage admission and collector operation under their current policies.

The language-neutral fixture drives HTTP 507 through the real content adapter. Ajv validated the fault contract independently, and SQLite calculated the space figures used to verify the two rendered messages. The test originally failed on the generic code. The focused run passed 5 tests and the wider remote-operation run passed 38 tests, with 505 assertions.

The responsible cache host is the signed fleet publisher `g1-server`. Two owner-side dry runs refused because its collector was busy. No space was removed and neither dry run established that the lock holder was stale. The native renderer still waits in normal host capacity and the local Rust suite is compiling dependencies.

A live read-only Linux fleet leases request returned the new `fleet-store-full` fault and independently confirmed the server still had 9.91 GiB free with a 9.91 GiB reserve. The request produced no worker test result. The local Rust route had emitted 233 compiler artifacts by this checkpoint.

# Mounted HTTP Worker

The mounted HTTP transport prepares requests on its retained authority, stores admitted dispatches in their connection slots, and sends one dispatch at a time to a dedicated thread. Immediate responses, including cancellation notifications, remain on the authority. Completion is matched to the connection generation before the retained request bytes are released. Shutdown closes admissions and waits for active dispatch completion.

The quick fixture connection constructors include the pending slot. A mounted native fixture holds a tool open, verifies cancellation through another connection, and checks that shutdown waits for active work while cancelling queued admissions. Compilation and execution remain to be verified by the main task.

Worker startup now returns a typed error, both channels have one slot, and sending from the authority is nonblocking. The checked-out connection key identifies the owner to terminalize if the worker disconnects. The pinned Rust parser accepted the transport state, surface, and quick fixture files; worker spawn and channel disconnection failures have not been injected in a test.

The mounted scenario uses a language-neutral JSON fixture. Its shutdown check observes cancellation in the active tool and verifies queued work never enters. A separate Node fetch oracle uses the same cancellation input and status; it requires a live mounted endpoint with the fixture request already active. The JSON, Node syntax, and Rust parser checks passed. The oracle has not yet been run against the mounted endpoint. The changed transport test paths are at most 162 UTF-8 bytes.

The direct native SDK HTTP smoke passed with the dedicated worker. The live BIM cancellation probe then exposed a process-aborting stack overflow in the worker while the same model opened in stdio. The worker now requests the same 64 MiB stack as the serving and inference workers through `semio_framework_async::WORKER_STACK_BYTES`. This is a bounded stack allocation for the single dispatch worker.

A real local HTTP replay used the already linked executable with `RUST_MIN_STACK=67108864` to test the corrected stack size ahead of compilation. Its isolated endpoint created a valid BIM artifact, reported `loading-document` using the request's progress token, accepted a second authenticated HTTP cancellation with status 202, and returned `CANCELLED` to the original request. The source change itself still needs a freshly linked replay without that environment override.

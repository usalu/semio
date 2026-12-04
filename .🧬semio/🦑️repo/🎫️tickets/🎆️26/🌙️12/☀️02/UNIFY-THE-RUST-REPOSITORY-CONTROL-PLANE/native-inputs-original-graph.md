# Native Task Inputs From the Original Graph

The public single-task `repo --tool=semio inputs` path now projects from the graph already authenticated for the Original build invocation. Pinned runs keep the existing publication reader open during projection. Resident runs derive the original exact root, arguments, and selection again inside the issued control after validating the service result and its graph digest. The Rust task-model projection runs under that control. A missing, different, or unproved selection cannot enter this path. Nx still resolves its own task inputs, and Bazel remains with its existing owner.

The service no longer computes unused task keys or probes runtime commands for read-only Semio inputs. The invocation does not prepare action tools, republish an equivalent graph, or pass through an ambient handoff between graph admission and projection. The existing localized TypeScript projection remains the fallback if the permitted worker cannot be selected. Source capture, publication, and lease ownership remain with the existing graph/runtime owners.

## Authenticated public proof

The immutable Rust Mach-O frontend SHA-256 `3f9904e79977c62767ed5a6bb84ffa0b5b97bd8557d178bbf6c65dfa16c7d653` and its retained comparison consumed a real private published graph. The pinned fixture passed 126 assertions across six bilingual cases, including refusals. The expanded fixture passed 132 assertions with an additional public Rust invocation of a private resident socket under the complete build Original. It matched the pinned/retained result byte for byte and verified the reader did not enter action setup or republish the graph. That invocation took 315 ms. The full fixture suite took 14.13 s, including private publication and retirement. The resident trace records 29.3 ms for the Rust task-input projection. The focused service/request suite passed two tests and 16 assertions, including independent Ajv validation and rejected ambient or altered evidence.

Reproduction inputs are [the public fixture](verify-public-input-fixture.ts) and its [Original build entry](input-fixture-door.ts). Prior direct worker parity is recorded in [the native build input proof](📋️native-build-inputs.md).

## Full checkout observation

A real installed `repo --tool=semio inputs @semio-tech/framework-io-base64-rs:build --lang=en` reached the live graph owner at 11.6 s. The owner requested 3,490 MiB, received 2,312 MiB, and had observed 52,263 distinct source paths when the owned public invocation was interrupted after 45.03 s. It exited 130 and released the lease. The private fixture verifies the public projection and retained parity. Whole-checkout cold graph completion and a standalone Rust graph authority remain unverified.

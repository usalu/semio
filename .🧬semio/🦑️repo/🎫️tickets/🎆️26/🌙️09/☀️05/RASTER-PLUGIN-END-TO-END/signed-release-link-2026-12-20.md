# Signed Release Linkage

The live release cache imported `verifyStableIdentityV1`, but the identity module did not export it, despite the declaration file claiming it twice. Authenticated g1-m04 and g1-m02 supplied identical module content and the same authored verifier. Restored that exact verifier block without changing policy, signing or verification semantics, and removed duplicate declaration lines.

Both the identity and signed-release modules now import (run 20261220T151113575Z-43251-zbqkul). The existing release-cache suite passed 2 tests and 29 assertions, including wrong-signer refusal and a Python oracle (run 20261220T151209365Z-49652-bq24hf). Mocked verifier success, refusal and unsupported-platform cases also passed (run 20261220T151148763Z-47479-fbumgu). No full promotion or Cargo build was started.

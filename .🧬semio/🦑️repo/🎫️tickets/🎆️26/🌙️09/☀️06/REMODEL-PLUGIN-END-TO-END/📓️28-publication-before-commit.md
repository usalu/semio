# Repository artifact before-commit verification

The private directory-backed `🧪️native-site-real-group.test.ts` now exercises the actual `stageRepositoryArtifacts` publication owner and its forwarded `beforeCommit` callback. On success it independently reads and hashes the prior file inside the callback, then observes the new bytes in `onPublished` and checks their exact order. A subsequent callback refuses with an exact error object; no publication notification occurs and independent filesystem reads and SHA-256 checks show the previously published payload and `.semio-artifact.json` remain byte-identical. The outer accepted-operation scope rethrows the same refusal in its aggregate on retirement, as expected.

The focused case passed 11 assertions. The entire private fixture file then passed 3 tests and 22 assertions using the declared directory backend. The test only changes ticket fixture code; it does not prove complete Vite Source closure or production release admission.

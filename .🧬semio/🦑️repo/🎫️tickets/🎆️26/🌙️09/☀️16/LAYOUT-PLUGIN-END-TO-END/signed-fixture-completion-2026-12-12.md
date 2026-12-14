# Signed Fixture Completion

The parent previously accepted a zero child exit after sending the listener. The owned fixture protocol now requires a `complete` frame bound to the child PID, nonce, and source digest after the fixture callback returns and the listener has been received. The existing terminal status check remains required.

The focused pipe regression first reproduced the zero-exit acceptance. After the change, `repo test-file` passed both pipe cases and the protocol test (3 tests total), including comparison with Ajv. The verified source snapshot was `sha256:f49d5418ed03`. No native build or browser acceptance run was performed.

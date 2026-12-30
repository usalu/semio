# Staged-lock conflict fixture

The focused batch fixture stages a Cargo.lock that the batch must regenerate, seals both source stages, and verifies the exact conflicting lock path in the failure, zero Cargo calls, no output stage, and unchanged input descriptors. Red run `20261229T155748555Z-31495-mqpcau` observed the former generic stale message. After the concurrent production change, green run `20261229T155827840Z-33135-e35dcs` passed all five assertions. This worker changed only the test and this report.

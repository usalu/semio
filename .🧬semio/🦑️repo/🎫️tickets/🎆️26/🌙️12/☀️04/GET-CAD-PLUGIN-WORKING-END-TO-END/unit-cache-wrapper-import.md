# Unit Cache Wrapper Import

CAD run 20261217T075719140Z-15358-80gu41 reports that sealing the compiler wrapper fails because uploader does not export `processAliveV1`. The live wrapper imported that symbol and passed a parent option to `drainUploadsV1`; the current uploader exports neither that symbol nor a parent option, and the newer core command already calls the detached uploader with only idle and takeover options.

Aligned the wrapper command with the actual uploader contract and added a direct wrapper module import regression to the seal import-scan test. A focused repo test-file was requested; no Cargo files or managed heavy tests were touched.

The focused test request was cancelled before it produced an attributable result while CAD capacity was contested. The wrapper fix and regression remain unverified at runtime.

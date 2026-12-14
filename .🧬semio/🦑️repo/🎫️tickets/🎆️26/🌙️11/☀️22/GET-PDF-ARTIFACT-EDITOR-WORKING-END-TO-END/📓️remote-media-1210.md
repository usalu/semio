# Remote media-in attempt

One `repo test-file --remote-only --language=en --json` invocation targeted the registered PDF 1.7 media-in Rust test file. Its sealed source snapshot was `sha256:cc54e755ec03`; the tool reported all 221 consumed files unchanged on the live tree. It exited 1 with `no-idle-machine`, before executing the test, and did not fall back locally. The JSON reports one failed route, zero passed tests. Generated output is in `🗑️generated/remote-media-1210.json` and `remote-media-1210.log`. This is an infrastructure refusal, not a media-in test verdict.

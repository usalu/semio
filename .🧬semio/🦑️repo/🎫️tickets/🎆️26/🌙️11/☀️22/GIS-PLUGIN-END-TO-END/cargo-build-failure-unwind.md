# Cargo Build Failure Unwind

The V22 log records rustc exit 143 followed by cancellation from the test-file owned execution, a false build-finished frame, and unit-history publication failure after the original script terminated. The streamed output observer received the frame before forwarding it and aborted the wrapper on this valid Cargo failure.

A false build-finished event now keeps the preparation deadline and signal intact, so the wrapper can settle, publish telemetry, return its actual failure, or retry. Subsequent unsuccessful attempts are allowed and a successful attempt starts the runtime budget. A zero exit after only failed frames remains refused; malformed events, a duplicate success, and expired deadlines still cancel. The observer retains the original external cancellation path.

The focused Cargo phase suite first reproduced the two regressions and then passed 6 tests with 37 assertions, using JSON fixtures and SQLite as an independent event oracle. No native build was run.

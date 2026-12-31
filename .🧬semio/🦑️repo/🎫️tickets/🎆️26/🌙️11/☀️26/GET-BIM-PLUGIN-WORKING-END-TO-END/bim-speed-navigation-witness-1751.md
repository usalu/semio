# Speed navigation witness

Every measured Plan pan and zoom leg captures nonblank canvas hashes before and after timing. Every World zoom and orbit leg compares live viewport camera position, target and zoom. Each zoom direction has its own frame-collection interval, and its intermediate read occurs only after the previous collection stops. The proof requires a changed, valid witness for pan and orbit and both zoom legs, without changing the existing 16.7 ms frame target. A changed Plan image is an observable viewport witness, not independent proof of a particular transform.

The producer sequencing, neutral positive/negative vectors, SQLite comparison, complete speed proof and captured suite passed 48 tests in `20261230T175125726Z-65789-3fir43`. The updated disposable installation rehearsal passed separately in `20261230T175133209Z-66190-bj042r`. No real browser was launched; the actual current candidate and its canvas/camera behavior remain unverified.

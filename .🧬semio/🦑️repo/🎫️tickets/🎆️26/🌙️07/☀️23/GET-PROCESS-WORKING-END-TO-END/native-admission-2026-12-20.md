# Native Image Admission

Existing native image opens use nonwaiting image custody. The previous acquisition also used a zero timeout for the shared SQLite directory admission gate, so transient gate contention failed the operation before it could inspect the actual image lease. The native owner now uses the existing bounded fresh-lease retry policy for nonwaiting acquisitions. The actual image holder remains a nonwaiting refusal, and the original control retains cancellation and deadline authority.

A regression held the real SQLite admission gate and reproduced the reported zero-timeout failure before the change. After the change it passed and reached the expected absent-image result. A second regression held the actual image resource and confirmed the typed refusal in four milliseconds. Both focused tests passed on macOS.

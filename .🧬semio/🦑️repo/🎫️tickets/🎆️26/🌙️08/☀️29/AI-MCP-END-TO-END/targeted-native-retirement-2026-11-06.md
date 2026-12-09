# Targeted Native Retirement

The actual Source now selects a physical native recipient by its sealed Source, binding, slot and generation. It settles existing prepaid return inboxes, then applies the original physical close only to that recipient. An already closed generation cannot close a reused slot. Generic Source closure shares the same implementation.

After every Source child and native return inbox has returned, a scoped unit callback can borrow the actual unloaned root payload under its bank mutex. This does not issue a new lease or currency. The stronger OriginalNativeRetiredWitness still requires all Source children and inboxes returned and actual producer closure. The History consumer must mint that witness before entering the root visit, because that visit retains the bank lock.

The language-neutral schema/fixture and independent SQLite oracle pass (one test, three assertions). The native fixture exercises real Source birth, foreign refusal, rejection while child loans remain, observed physical release receipts, producer-only closure with retained history, the original strong witness, root visit, closed-root rejection and reused-slot safety. It is authored, not yet native-qualified.

Context Source closure is 25 files, 261997 bytes and 1728 active lines, below unchanged 32-file/262144-byte/4000-line caps. Sharing genuine Source recipient validation and physical close removed duplication; no tests or captures were discarded.

# Funded backing concurrent allocation

The post-await receipt verification compared sparse backing allocation at two independent file observations. An attached compiler image may allocate or release blocks concurrently, so equality was not an identity invariant. The reader now verifies that each observation is bounded and that device and inode match, while retaining the authenticated receipt bytes, stamp, original funding, and boot binding.

The language-neutral backing cases and independent SQLite predicate cover growth, deallocation, changed inode and device, and a bound exceeded at either observation. Red run: 20261221T001639615Z-31536-3zoocg. Green run: 20261221T001708441Z-31776-j8z6cl, four tests and 48 assertions including the actual retained receipt read across reboot. The fixture evaluates paired observations; it does not simulate a concurrent live writer. Full installer and browser lifecycle remain the parent’s verification.

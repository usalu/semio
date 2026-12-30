# Store close preparation

Restored the missing TypeScript close endpoint against the existing Backbone close wire types. It reserves accepted work before invoking it, seals admission during preparation, waits accepted work and folder settlement, checks the exact document and client before and after settlement, and sends ready, unsaved or stale. Rejected work stays fail-closed for that owner.

The focused endpoint suite passed three tests and 17 assertions, including synchronous reentry, changed owner and unsaved recovery. The existing real held-folder PUT close test also passed. No native build was started.

The fix was reapplied after a stale peer copy returned. The current suite again passed 3 tests and 17 assertions, run `20261226T215658806Z-62953-wqlpsh`. Backbone close parser and schema are present; peer test recovery was blocked by a mesh timeout.

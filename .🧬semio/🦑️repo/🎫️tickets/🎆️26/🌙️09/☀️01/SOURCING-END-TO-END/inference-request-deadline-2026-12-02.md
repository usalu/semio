# Inference Request Deadline

Approval and undo preflight already reject deadlines at or before the supplied current time and enforce the schema's maximum lifetime. Their durable identity now retains that exact validated deadline as an optional value. Recovered checkpoint identities have no live HTTP request and carry no deadline; recovery does not invent an expiration.

A retry may match an already admitted operation despite presenting a different request deadline. The resident Source must use the previously retained identity's deadline, and the Ready-state pending identity must not be overwritten by a joining candidate. Assembly and Journal states already retain their existing identity.

The focused approval admission law checks the retained deadline and rejects an expired request. The publication law also supplies a later matching retry deadline and checks that the original deadline remains resident. Compilation and execution are pending the coordinated check.

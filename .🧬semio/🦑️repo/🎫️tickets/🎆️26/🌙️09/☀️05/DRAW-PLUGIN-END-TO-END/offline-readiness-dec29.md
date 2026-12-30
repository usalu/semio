# Offline readiness verification

A page without a controller could previously announce offline readiness after an active worker broadcast; a failed refill left a prior readiness marker in place. The launcher now accepts readiness only with a current controller and, when supplied, that controller as message source. It clears the marker on controller changes, refill progress or failure, and rechecks when control is acquired or connectivity returns. A stopped refill also removes the displayed ready notice.

Progress broadcasts are serialized before terminal refill messages. A delayed-client regression reproduced a ready notice overtaking progress before this change. The boot and offline-worker suites passed 34 tests together through `repo tools exec --light bun -- test`.

Readiness describes the last completed refill observed for the current controller. Cache eviction between checks has no observable event and is not continuously detected.

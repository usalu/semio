# Retained Hub Run Readiness

The managed collaboration continuation now freezes the exact owner log through its readiness line. For an explicit source cut, it checks that the retained-session record has the same source digest, loopback origin and physical data root as the owner. It samples `/readyz` directly before provisioning and after both locales to bind the verified native listener to the same Hub run ID and local bootstrap mode. The listener and complete log prefix are rechecked after each sample. The catalog check additionally requires the three individually verified Sourcing extension claims for exact-cut acceptance.

The ten Python continuation tests passed. SQLite independently checked eight readiness identity cases, and the HTTP fixture exercised loopback request shape, the body limit and connection cleanup. A real authenticated Hub run remains pending.

# APFS Host Commitment Diagnostic

The actual APFS host-ledger admission refusal previously reported only that its reserve would be exceeded. The owner now raises a schema-backed typed error with measured available bytes, effective floor, already-held commitments, requested bytes and an exact decimal shortfall. Its reason distinguishes a request that does not fit even without outstanding commitments from one excluded by those commitments. The message retains the existing refusal prefix and includes the bounded facts, without an absolute path or container identifier. The original inequality, admission, reserve and durable journal remain unchanged.

Four neutral capacity cases passed against independent SQLite and strict Ajv (26 assertions), and the existing journal replay test passed (26 assertions). No host allocation, mount, journal mutation or heavy build ran. The next source-current real attempt is needed to report the actual machine deficit.

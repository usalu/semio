# Graph checkpoint codec

The canonical graph codec was missing. A managed source cut retained the earlier self-contained gzip and SHA-256 implementation. Restored that algorithm at the shared graph codec path with empty-record support and an injectable encoder required by current tests. Both owner checkpoint and graph persistence use that shared path.

The focused codec and pack tests failed on the missing import before restoration and passed afterward (two tests, 28 assertions); fflate independently reads and writes gzip, and Ajv validates the pack header. The full graph was not run.

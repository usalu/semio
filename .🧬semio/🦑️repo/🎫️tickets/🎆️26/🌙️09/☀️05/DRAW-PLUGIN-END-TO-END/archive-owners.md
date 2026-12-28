# Document archive owners

Restored the missing archive-pair and archive-size source owners used by the ShellHost document backbone. The pair logic preserves the prior inline behavior from HEAD: an empty SPR decodes the pack as an archive; a nonempty SPR makes a parent pair with no members. The size check uses the canonical exact encoded-length measurement against the same archive byte ceiling, avoiding allocation of a second encoded archive.

The neutral JSON fixture covers both pair paths, malformed input, encoded length and over-ceiling admission. Bun tests passed: 2 tests, 10 assertions, including comparisons using Buffer and the independent archive encoder. The parent owns the subsequent canonical renderer linker run.

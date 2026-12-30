# XML attachment candidate counts

Opening a GAEB bill or an ÖNORM ONLV document now uses the existing Tender attachment-count callback. Counting walks the parsed XML tree used by the bill reader. It matches GAEB block and inline images, ONLV graphics table entries, and ONLV parameter-list covers in the document namespace. Counts are structural, so a supported attachment location with damaged binary data still appears as a candidate. The existing attachment-import action validates payloads when invoked.

The shared fixture covers both document families, corrupted payloads, additional candidates, foreign elements, and a document without attachments. The tests verify counts independently with the xmldom XML parser. The new tests failed before implementation and passed afterward. The XML round-trip and both existing XML media suites passed with them, for 28 tests total under the native Node runner.

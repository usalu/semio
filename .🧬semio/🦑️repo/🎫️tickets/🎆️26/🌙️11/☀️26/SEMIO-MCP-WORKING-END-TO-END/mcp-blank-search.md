# Blank Capability Search

`search` now treats an empty or Unicode-whitespace-only query as a filtered catalog listing: matching IDs are sorted ascending with score zero. The existing gateway pagination consumes this stable list unchanged. Nonblank queries that tokenize to nothing, including punctuation and stopword-only text, still return no hits; ranked queries continue through the existing scorer.

The portable `blank-queries.json` and focused owner test cover empty and whitespace inputs, reversed source ordering, unfiltered and owner-filtered lists, a missing owner, zero scores, punctuation and stopwords. The pre-existing whitespace owner test also applies. `repo limits` passed for both changed Rust files. Native tests and a live MCP search were not run while native capacity was constrained, so the behavior has not been verified against a newly built gateway in this investigation.

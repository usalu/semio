# Bootstrap Authorizer Candidate

Repo stage `.cache/aa` contains an isolated candidate based on the recorded live authorizer. It restores the retained-cut entry-site validator, literal entry traversal and sealed entry exclusions, and adds a provisional worker-role validator checking captured exported `*_ROLE_V1` declarations against command-entry `args[0]` comparisons. Live owners were not edited.

The existing entry-closure and entry-sites tests were requested with `repo stage test .cache/aa -- <entry-sites test> <entry-closure test>`. Run `20261213T185648507Z-95833-zs7zpl` created a short overlay then began its full live-tree mirror. It was cancelled before tests started to respect the no-heavy-work constraint; there is no passing test result.

The candidate is not ready to land. Its new worker matching is lexical, so comments or string literals can satisfy a comparison and equivalent dispatch forms can be rejected; the test fixtures do not establish resistance to spoofing or cover altered syntax. A parser-backed identity/dispatch check with negative tests is needed. The prior cut predates the worker validator and cannot prove that the provisional implementation preserves its intended stricter semantics.

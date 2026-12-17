# Graph policy help defaults

The public option description said every graph read defaults to fresh. The Rust query parser defaults its admitted queries to current, and managed whole-graph queries also default to current. An ordinary managed single-project fallback can default to fresh. An explicit flag takes precedence over `SEMIO_BUILD_GRAPH_POLICY`.

The authored bilingual text, the two embedded catalogues, and the graph rows in the checked-in snapshot now describe those scopes. The targeted help test failed with the old text in `20261217T074708874Z-21734-j724gb` and passed in `20261217T074755093Z-22327-ufnqj4` with 12 assertions. The full snapshot test already differed on fleet and pressure options when the graph wording was still unchanged. No general snapshot refresh or installed activation occurred. [CLI audit](cli-help-native-owner-audit.md)

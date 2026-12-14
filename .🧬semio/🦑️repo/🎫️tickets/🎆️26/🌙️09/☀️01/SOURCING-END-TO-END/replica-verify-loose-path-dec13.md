# Replica Verify Loose Object Paths

The published Rust verifier mounted a missing test module. The exact test path had no candidate in the checked restore or conflict records. The authenticated predecessor for the parent module has the same bytes as the live parent and also refers to the absent child module. The replacement tests exercise the surviving classifier and summary directly.

The classifier allowed slashes inside the object name because its byte check ran over the directory, separator and entire remainder. A nested name with the right byte length could be treated as an object ID. The classifier now checks the two hexadecimal components separately, retaining the existing lowercase SHA-1 path shape. The fixture has seven object paths including nested, non-canonical and wrong-length shapes, and four drift summary groups. An independent Python regular expression and SQLite grouping passed. The source wire check failed before the classifier edit and passed afterward.

The scoped file and test paths passed `repo limits`. The real Rust fixture execution remains pending.

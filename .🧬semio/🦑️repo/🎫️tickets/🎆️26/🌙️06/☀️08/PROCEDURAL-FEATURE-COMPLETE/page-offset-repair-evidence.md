# Flow preview page offset repair

The setPreviewOutlinePage action consumes an f64 and constructs a command whose offset is u64. The preview outline publishes integer row-page steps. The only page_offset call is the action parser; the declared module did not exist in the source cut. No earlier implementation was found in the available Git history by git log --all -S page_offset.

The restored function accepts finite, nonnegative, integral f64 values strictly less than 2^64. The exclusive boundary matters because u64::MAX rounds to 2^64 in f64; casting that value saturates and would silently accept an invalid offset. Negative zero maps to zero.

The language-neutral fixture is page-input/🧪️tests/cases.csv. The Rust test module directly calls the production function with every fixture row. The independent decimal.js oracle in this ticket passed all 14 cases from the maintained fixture in repository run 20261227T031717268Z-70777-nt30yx. It converts each binary64 input to an exact integer before comparing against the arbitrary-precision 2^64 bound. repo limits passed for the source module declaration, with no violations.

The standalone Rust fixture runner page-offset-check.rs directly imports the production module; compilation through repo tools exec --light rustup -- run stable rustc was cancelled after waiting over two minutes for the repository capacity grant (run 20261227T031523916Z-66693-cvh3b2). It has not yet been executed.

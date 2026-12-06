# Fleet chart column aggregation

The Fleet overview folds CPU and work-unit buckets into terminal-width columns. Its old inner loop scanned every bucket for each column and allocated a list of overlapping buckets. The Rust reader now advances two indices through time-ordered bucket starts and ends, then accumulates the visible samples directly. Unsorted observations or nested ranges use a full scan and preserve the original tie order. Equal start times still choose the last input, and zero-width source buckets occupy one millisecond.

The portable cases cover overlapping rows, unordered starts, nested intervals, repeated column boundaries and zero-width buckets. SQLite independently reproduced weighted means, extremes and the most recent value. The Fleet suite passed all 31 ordinary tests with the original implementation and again after the change. The two optional mounted-store tests were excluded from this suite.

An optimized standalone harness ran 50 folds of 4,000 ordered buckets into 192 columns. Three original measurements took 49.4–58.4 ms, and the same three runs after the change took 1.08–1.09 ms. Both measurements use the actual fold extracted from the source with the same compiler, rounding and input. This measures local aggregation only. The mounted-store refresh also spends time reading shared files. The change follows the b9a28 release cut.

[Portable SQLite check](verify-column-fold.py) · [Benchmark](bench-fleet-column-fold.py) · [Original measurements](🗑️generated/routes/column-fold-before.log) · [Current measurements](🗑️generated/routes/column-fold-after.log) · [Fleet suite](🗑️generated/routes/column-fold-after-suite.log)

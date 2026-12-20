# Compiled Input Visibility

The schema compiler now computes `shows_inputs` from resolved top-level declarations using the same Hidden presentation predicate as the time-travel panel. Refused compilation retains the conservative visible fallback. The generated mutation record carries the fact for the time-travel consumer. Inspector fixture definitions each contain a visible `/item`.

The existing compiler corpus test now compares the compiled fact to the independently parsed neutral expected inputs. A Bun inspection of that corpus found 20 visible, one all-hidden and one empty successful case. The Rust test was not run here; the owning end-to-end run will compile the changed crates.

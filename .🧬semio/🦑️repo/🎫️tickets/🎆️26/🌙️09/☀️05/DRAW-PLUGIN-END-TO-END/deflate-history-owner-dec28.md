# Deflate funded history owner

Removed an accidental unused duplicate reserve_funded method from the InflateHistory enum implementation. Inflater already handles the Cold branch as a zero-work no-op and calls RetainedInflateHistory::reserve_funded for the retained branch. The retained physical allocation, fault receipt, and close logic remain unchanged.

The existing language-neutral history-effect.json fixture covers granted and denied allocation, and the focused Rust suite also covers allocation failure and its original marker and work receipts. Focused repo test-rust for both tests did not return promptly and was cancelled to avoid competing with the live build. No Rust test result is claimed.

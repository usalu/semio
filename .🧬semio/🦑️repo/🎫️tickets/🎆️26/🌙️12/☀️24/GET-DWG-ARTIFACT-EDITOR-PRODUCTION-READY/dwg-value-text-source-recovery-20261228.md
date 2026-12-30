# Borrowed UTF-8 module recovery

The corrected DWG launcher exposed a missing `text_source` module in the shared value-control contract. The live paged and shared UTF-8 owners already reference the moved trait. The earlier captured checkout still contained the trait and the contiguous implementations for `str`, `String`, and borrowed references in the paged value source.

The mounted read module now contains that same borrowed-text contract and those three implementations. Shared and paged storage keep the live implementations in their own owners. The recovered module adds neither allocation nor an additional ownership path.

The focused test reproduced the missing mount in `20261228T040811610Z-11438-no2qeb`. The paged byte and UTF-8 suites then passed two tests with 53 assertions in `20261228T040846261Z-13377-0498nh`, using independent SQLite byte counts for empty, ASCII, multibyte, combining, and NUL text. Tree-sitter parsed the recovered module and the Rust regression in `20261228T040846281Z-13376-c7frmx`. Native compilation is pending.

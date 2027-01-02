# Media cursor lifetime parse failure

The frozen 0ca release cut failed on a malformed double lifetime application to `OriginalMediaRecipient`. The live `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️original-media-cursor/🦀️.rs:295` already contains the peer repair `impl<'a> OriginalMediaRecipient<'a>`. The adjacent cursor and buffer carry the same borrowed result and source loan lifetime, buffer donation transfers those references into the recipient, and recipient emission transfers the loan to intrinsic media. No other malformed double generic application was found in the plugin search.

Independent tree-sitter-rust parsed the entire live file without syntax errors (20270101T150118389Z-92652-ivqxgb). This does not typecheck or prove borrow correctness. No product file was edited and no compilation or release was started.

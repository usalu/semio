# Compiler diagnostic path

Run 6 lost its first Rust compiler error because the live component pass called the reporter without its newly required diagnostic log path, and the reporter dereferenced that absent value. The pass now supplies the exact bounded log it already writes. The reporter also accepts an absent path and still prints the error, omitting only the path suffix.

The added neutral-fixture regression reproduced the TypeError before the fix. A direct pinned Bun check against the same production reporter and fixture passed for both absent and present paths, including the error code and actual path suffix. The broader diagnostic test had three passes and the expected new failure before the fix; its post-fix runner was stopped because its imported stub initiated unrelated source-admission work. No build was started.

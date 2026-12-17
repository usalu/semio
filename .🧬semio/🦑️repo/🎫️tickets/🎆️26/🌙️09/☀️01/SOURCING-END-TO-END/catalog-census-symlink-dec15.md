# Catalogue Census Symlink, December 15

The light live-tree integration test fails at `sourceDeploymentOwnersV1`’s symlink assertion. An independent walk using the fixture roots and exactly the census excluded-name set found one eligible symlink: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/📤️dist/prototype`. It points to the absolute managed products-cache path `.cache/b/p/m/a/ts/e6e47bd925ccef535dc6774fe84e3921/prototype/out`, currently absent, so the link is dangling. Git lists no tracked files under that output directory and `.gitignore:15` ignores `📤️dist`. This is a local managed TypeScript build-output projection, not evidence of an authored source symlink.

The census excludes plain `dist` but not `📤️dist`, so it descends into the ignored output directory before asserting no symlinks. The build graph’s never-input roster explicitly excludes `📤️dist`; its snapshot closure test describes using this roster, so a normal source snapshot should omit the directory. A managed December 15 baseline also failed the same generic assertion, but it did not record the path; it cannot establish that the earlier failure was this link or that a current managed test will pass. No path was removed or validation altered.

## Fix and verification

The census now excludes exactly `📤️dist` alongside `dist` and continues to reject links elsewhere. An optional test workspace makes the same walk exercisable against a bounded fixture. The language-neutral fixture checks generated versus source names against SQLite, creates a generated output directory link and a source link, and verifies the former is skipped and the latter refused. The initial focused test failed on the old walk, which ignored the fixture root and hit the live output link; the new isolated test passes. Windows uses a directory junction to avoid requiring symbolic-link privilege.

The light Bun run of the focused test and live catalogue integration passed 11/11 tests with 53 assertions, including the formerly failing independent source census and Forms/Sourcing coverage. The shared link was not removed.

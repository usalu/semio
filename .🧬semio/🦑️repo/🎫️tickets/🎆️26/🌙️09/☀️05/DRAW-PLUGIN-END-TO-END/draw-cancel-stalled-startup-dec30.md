# Draw startup Cancel while the browser cache is stalled

Cancel now changes the launcher to its localized cancelled notice and offers Try again or Open online immediately. Before the fix, the notice still said Downloading until a pending CacheStorage call returned. A later cache refusal from the cancelled attempt no longer changes the retry’s notice or causes an editor start.

The language-neutral fixture covers a stalled cache open, read and write with English and German controls. All three mounted DOM cases reproduced the issue. The tests now pass and verify that a late error from the first attempt leaves the retry active, and that Open online can end the wait. The combined launcher and offline suites passed 107 tests across 19 files. Native cache calls may still complete independently after cancellation.

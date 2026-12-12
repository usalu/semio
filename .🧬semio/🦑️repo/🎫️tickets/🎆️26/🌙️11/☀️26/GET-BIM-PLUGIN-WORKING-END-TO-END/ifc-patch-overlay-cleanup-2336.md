# Patch Overlay Cleanup On Restore Failure

`stageRealFoldersV1` creates an owned `.real` sibling while materializing a patch overlay. Previously cancellation or an error before its final removal could leave that sibling behind; a later patch run correctly refused to overwrite it and could not retry.

For patch-backed stages, the owner now records the created directory device and inode under the existing overlay lock, checks that identity before restore and normal removal, and cleans the same physical directory in the outer finally if restore fails. A missing directory needs no cleanup; a changed identity or symlink is refused and left intact. The main overlay still receives its own identity-checked cleanup; the lock is released in a finally. Ordinary stage behavior is unchanged.

Focused source test `20261210T233615203Z-34651-50cbaq` passed 3 tests and 40 assertions, including a real restore cancellation with `.real` absent afterward, an independently replaced `.real` retained and a refusal, and no fake Cargo dispatch on either failure. Existing ordinary stage suite `20261210T233615196Z-34652-6i5z1k` passed 11 tests and 127 assertions. This is source-level validation, not a sealed installed-command execution or actual compiler run.

Current stage owner SHA-256 `4c98a1d89b18bdc8c2d2e2abbe71f19f6333adb264648fdf89b43015ea6a87f9`, focused test SHA-256 `d8092d1799821ab4a3ad85fa898e2c8193e3648569670c3529712a3351b9fe44` (`20261210T233621304Z-34749-a89jor`). The prior sealed 0fe door contains the earlier stage source `81b4c8c23ced4c1803ea38b7d63d821ea691014403fbbde18919f342a722ca8c`. The already-queued negative descriptor test can prove only that earlier sealed patch reader; a new source-bound implementation receipt is needed before claiming this cleanup is in the running command. No promotion, stage dispatch or compiler was started by this work.

## Exclusive creation follow-up

A second race allowed a foreign `.real` to appear after the initial absence check but before creation. The old patch path recursively deleted it. Patch mode now uses exclusive `mkdirSync(keep)` without a preceding removal; ordinary stage keeps its existing behavior. The focused test inserts a foreign sibling during `progress.sync.full`: red `20261210T233807207Z-35942-08xzj9` showed the old code continued after deleting it, and green `20261210T233819789Z-36098-7k324s` passed 3 tests and 44 assertions, preserving the sibling and never dispatching Cargo. Ordinary stage `20261210T233819782Z-36099-ohva31` passed 11 tests and 127 assertions.

Final stage owner SHA-256 `e4d4162f5c7a4f7f2380588119a04dfa43ee24440d85efad1e36086fada45fcb`, focused test SHA-256 `c2e5f0508dfbc45cef74f444650777a6f0503eea5f8ba3ede5861990c359df13` (`20261210T233826668Z-36223-yb4cvg`). Earlier source and sealed digests in this report are historical. No promotion or compiler was started.

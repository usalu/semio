# Draw late offline controller and basic abort support

When Open online won the startup race, browser registration could still finish later. The previous branch skipped its controller-change and update handlers. Both deferred-registration and deferred-activation fixtures reproduced the missing handler.

The launcher now attaches update handling when a previously issued registration settles, while leaving online startup independent of that wait. It does not request the background offline refill from that startup path. The first controller claim leaves the editor open. A subsequent replacement goes through the existing save barrier and reloads only when it has settled. The fixtures force both controller changes and a pending save.

The startup downloader also forwards external cancellation through the basic controller API rather than requiring `AbortSignal.any` or `throwIfAborted`. A controlled basic-signal fixture passed after reproducing the missing API failure, and the download still forwards the original abort reason. These checks cover the launcher and downloader, not every browser runtime capability.

All 70 focused launcher and offline tests passed. A controlled release passed independent staging, temporary promotion, and installed-byte verification. The [startup CSS parser fix](draw-startup-css-import-dec30.md) separately distinguishes unresolved imports from CSS comments and strings and passed eight focused tests.

The [compatibility audit](draw-boot-feature-cancellation-dec30.md) records the remaining browser evidence limits. The shared archive custody method was still absent on recheck. The official build jobs were still in host memory admission, and the Pages checkout still contains the previous preview.

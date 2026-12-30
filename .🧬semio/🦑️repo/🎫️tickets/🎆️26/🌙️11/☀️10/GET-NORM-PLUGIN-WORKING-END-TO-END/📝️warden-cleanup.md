# Warden cleanup and handover

The four requested cleanup failures had two causes. Offer settlement had no wake signal, so an asynchronously armed successor waited for the next pressure sample. The offer now notifies a one-shot listener on armed or failed settlement; the loop wakes and rechecks the same lock, source and candidate before sampling again. Unanswered offers continue sampling.

The disk fixture expected an unleased orphan sweep to be aborted and release a reclaim lease. That contradicted the controller’s documented detach behavior, which leaves an actual leased reclaim running across successful handover. The fixture now starts a real leased fake reclaim and checks that successful handover retains it, while rejected handover aborts/releases it and the incumbent keeps ownership. Source and candidate changes are injected while the asynchronous watermark settlement is in flight. No disk controller behavior was changed.

The cleanup and offer suites passed 13 tests and 70 assertions, including listener unsubscribe and wake ordering. Broader independent checks found one structured-versus-numeric Linux birth handover fixture failure, and two disk-watermark failures involving cooldown trace and inherited backing; these were not modified. No service was restarted.

## Structured birth fixture

The successor main injects `readProcessStartV1`, whose canonical `ProcessStartReadV1` is `number | gone | unknown` on every platform. The separate Linux-birth fixture instead injects `{startMs, bootAtMs, exiting}`, which that reader does not return. Its existing failure therefore does not demonstrate a live structured-birth regression; accepting that shape in the handover latch would create an unsupported second protocol. No production change was made for it. The focused cleanup and handover suites passed 13 tests and 70 assertions; the expanded armed suite exposed this separate fixture mismatch. Two unrelated disk-watermark tests also fail and were left unchanged. No Warden service was restarted.

# App creation cancellation

Both handle contracts accept an optional third `AbortSignal` in `createApp(appId, actor, signal)`. The adapter passes the signal to the kernel and retires a late successful provisional actor if cancellation occurred before channel publication. Kernel opening checks the signal before allocation and at existing opening turn, captured receipt, publication and mount boundaries; its opening timer wait is woken by cancellation. The existing failed-open retirement owns cleanup. An already submitted guest turn is not interrupted: it settles before the next boundary refuses, and no new turn is admitted.

Three fixture-driven tests pass for pre-abort, late returned actor retirement, pending timer wake and the in-flight turn boundary; three existing actor timer tests also pass. A strict TypeScript check rooted at module-loader exited 0. No native build or browser ran. The DocumentLibrary startup caller is separately owned.

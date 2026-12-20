# Daemon Check Cancelled

The targeted `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-replica-daemon --lib` remained active but repeatedly waited for memory growth while the host was under pressure and the check itself held a 2,088 MB reservation. It was cancelled to release resources for the readiness and replica services. It exited 130 and did not verify the canary diagnostic change. Re-run the check when capacity is available; preserve the unrelated concurrent changes in the same source file.

At that observation `repo fleet why-not-ready g1-m12` still reported `replica-catching-up`, and collection dry-run request `11aea1380e95` was still `requested` after its client timeout.

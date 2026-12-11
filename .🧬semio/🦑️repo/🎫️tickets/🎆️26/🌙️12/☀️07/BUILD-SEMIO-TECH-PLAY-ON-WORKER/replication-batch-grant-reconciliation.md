# Replication Batch Grant Reconciliation

Play source 5af1354e failed with duplicate HistoryFoldJob::batched_step_grant definitions. The public fold method scales a generic step quote per item. The original-receiver module independently defines a private bounded grant that adds per-item credits only while the original coroutine is actively pollable. Their purposes and algorithms differ; replacing either with the other would alter its resource contract.

Renamed only the private method and its original-step-demand call to original_batched_step_grant. The public API and both algorithms remain intact. The original module is compiled through the fold birth module.

Focused live-source repository Cargo check for semio-framework-replication-history --lib passed in release mode (run 20261211T053925043Z-22568-p5acf9, exit 0). The jobserver expanded its tokens automatically beyond the requested parallelism while the managed compiler budget remained 2 GiB.

# Reconcile Reservation Import

DIN native run 20261213T015428254Z-36382-xiy5jv failed with a single E0425: the reservations module calls the public primitive reserve_surface_reconcile_at_least but its super::* scope did not import the function. The primitive was already defined and re-exported. The reservations module now imports it directly; the guarded before-image was retained in the editing session. No sibling compiler errors were reported by this run.

The focused first-party semio_ui_runtime_reconcile::tests::resident_aggregate_admits_every_reconcile_slot was submitted through repo test-rust. It did not compile: repository disk reclaim did not reach its 17.5 GiB hard watermark after 147 seconds (approximately 10.8 GiB free). The waiting test was cancelled to release its scheduler grant; no test result is available. repo limits reports zero over-limit units.

A bounded read-only provider check through repo tools exec --light confirmed the primitive definition, public re-export, explicit consumer import and minimum forwarding. This is a source consistency check, not a Rust compilation. repo cargo provides no lower-disk admission override.

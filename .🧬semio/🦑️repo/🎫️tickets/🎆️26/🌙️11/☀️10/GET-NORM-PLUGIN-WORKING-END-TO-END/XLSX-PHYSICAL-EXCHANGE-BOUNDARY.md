# XLSX physical exchange boundary

Norm exchange consumes the XLSX snapshot model and its physical codec directly. The original physical encode and decode bodies now belong to that model; base IO reexports them through the existing base-model IO facade. The original OPC and XML checks, authority validation, and error types remain in place. Snapshot-model uses worksheet-edit storage traits but does not depend on base-model.

The existing language-neutral input fixture exercises XLSX round-tripping in `semio_s_plugin_norm_exchange::tests::every_input_format_round_trips`, and `semio_s_plugin_norm_exchange::tests::xlsx_is_read_by_calamine` independently reads the output. The snapshot compile unit passed `repo limits`; runtime and Cargo checks are pending the protected verification lane. Existing lockfiles changed only the exchange dependency array, with no registry re-resolution.

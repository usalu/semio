# Archive history envelope custody

Both archive transition validation and kept-load enumeration must check `is_history_transition` before classifying a load payload. A foreign schema with a valid load payload previously passed both checks. The neutral `🧪️archive-load-envelope.json` fixture exercises genuine history and foreign envelopes using the production encoder and `serde_json` fixture reader.

The 4096-byte, 1024-ID and canonical-varint checks in `archive_safe_transition_payload` describe its fast-path acceptance, not the general transition wire contract: `decode_history_transition_controlled` accepts revert/reinstate ID lists according to available payload length and reads variable-length strings without either fixed cap. The existing decoder fallback is retained, including its treatment of noncanonical encodings, to preserve histories that the protocol accepts. The archive walk still requires schema validation before invoking it.

The parent is coordinating compilation and test execution. No compiler was started by this task.

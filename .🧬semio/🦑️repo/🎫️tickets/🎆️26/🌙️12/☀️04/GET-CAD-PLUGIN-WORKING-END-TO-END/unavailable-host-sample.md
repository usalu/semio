# Unavailable Host Sample

The previously missing unavailableHostSampleV1 arrived in the shared decision module during inspection. It preserves the last measured sample and timestamp while marking pressure critical and counters partial. currentSample uses it only after refresh failure with a valid same-declaration prior sample; missing prior or cancellation propagates the failure. It is not treated as healthy.

Existing unavailable.test.ts checks the helper against SQLite and the stale-sample adapter tests cached, fresh and failed refresh, absent prior and admission hold. Attempted focused repo test run 20261217T035022025Z-20803-nuxnos entered live sealed promotion and was cancelled by its owner after waiting; no test verdict is claimed. No production source was edited in this investigation.

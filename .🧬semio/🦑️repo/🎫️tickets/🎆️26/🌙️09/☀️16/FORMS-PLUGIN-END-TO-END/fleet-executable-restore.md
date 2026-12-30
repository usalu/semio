# Fleet executable restore

Fleet content tree manifests currently attest paths, sizes and content hashes, not executable modes. The restore `place` function creates each file with mode 0644 and validates bytes; receipt verification does not establish execute permission. No separate attested executable-mode restoration path was found in the store-receipt fleet-content owner. The native transpiler requires X_OK, so a recorded receipt alone does not establish a runnable restored tool.

The declared whole Forms chain is `@semio-tech/framework-os-dev:build-forms-react` in release mode. Source evidence does not establish that a fleet invocation keeps all graph dependency actions and their executable intermediates on one worker without restoration; prior local graph admission was unfundable. The replica cut was stale at the last sample. No remote build, permission change, or dispatch was performed.

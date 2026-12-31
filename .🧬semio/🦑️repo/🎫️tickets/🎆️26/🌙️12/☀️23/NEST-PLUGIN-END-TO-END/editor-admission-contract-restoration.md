# Editor admission contract restoration

The frozen run 49475 failed with E0599 because `EditorApp<E>` forwards `command_reads_child_content` and `tool_run_child_input_key` but the live `ArtifactEditor` trait no longer declared them. Both hooks were restored in the trait with the existing app contract signatures and defaults: `false` and `None`, respectively. Existing editor implementations can override them; forwarding remains unchanged.

The separate `ArtifactApp` trait already contained both matching defaults. The existing surface fixture overrides both hooks for forwarding regression coverage. No build or test was run by this worker; the coordinator owns the checkout gate and launch. The coordinator's gate reproduced both missing declarations before restoration.

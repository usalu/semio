# Plugin child dependency contract

The recorded native check reported missing `ArtifactApp` methods `command_reads_child_content` and `tool_run_child_input_key`. The live runtime still calls both to guard publication and detect stale tool-run child inputs. The editor fixture and lifecycle laws already exercise forwarding.

Restored these hooks with conservative defaults on `ArtifactApp`, `ArtifactEditor`, and `ArtifactViewer`, and forwarded them through `EditorApp` and `ViewerApp`. The shared release coordinator owns the native build and test verification.

Extended the lifecycle law to verify both true and false command dependencies and both present and absent child input keys through the viewer wrapper. Tests have not been run in this lane.

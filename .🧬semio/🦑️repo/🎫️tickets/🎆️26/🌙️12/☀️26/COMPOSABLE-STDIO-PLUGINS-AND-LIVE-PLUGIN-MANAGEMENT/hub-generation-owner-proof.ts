import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const bootstrap = new URL("../../../../../../../🌎️hub/🏗️bootstrap/", import.meta.url);
const fields = ["artifact_authority", "verified_catalog", "artifact_creation", "gis_map_binding", "inference_runtime", "openable_catalog"];
const [state, boot, current, creation, upload, socket, watch, readiness, inference] = await Promise.all([
  readFile(new URL("🧠️state/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🧠️state/🔁️catalog-current/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🌱️artifact-creation/📨️routes/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🔌️document-socket/📦️original-upload/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🔌️document-socket/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🔁️catalog-refresh/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("🩺️readiness/📡️probes/🦀️.rs", bootstrap), "utf8"),
  readFile(new URL("💡️inference/🏭️assembly/🦀️.rs", bootstrap), "utf8"),
]);
const fieldNames = (owner: string) => owner.split("\n").flatMap(line => /^    pub ([a-z0-9_]+):/u.exec(line)?.[1] ?? []);
const owner = (name: string) => state.split("pub struct " + name + " {")[1]?.split("\n}")[0] ?? "";
assert.deepEqual(fieldNames(owner("HubCatalogGenerationV1")).sort(), [...fields].sort());
for (const name of ["HubState", "HubStateParts"]) {
  const names = fieldNames(owner(name));
  assert(names.includes("catalog_generation"));
  assert.equal(names.filter(field => fields.includes(field)).length, 0);
  assert(names.includes("artifact_creation_tasks"));
  assert(names.includes("socket_binding_gates"));
}
assert(state.includes("Arc::new(parts.catalog_generation)"));
assert(state.includes("HubCatalogCurrentV1::bind(catalog_generation)"));
assert(state.includes("catalog_generation: None,"));
assert(boot.includes(".into_catalog_owned_state()"));
function inOrder(source: string, ...fragments: string[]) {
  let index = 0;
  for (const fragment of fragments) {
    const next = source.indexOf(fragment, index);
    assert(next >= 0, "missing or out of order: " + fragment);
    index = next + fragment.length;
  }
}
inOrder(current, "read_owned()", "self.owns(expected)", "write_owned()", "Arc::ptr_eq");
inOrder(current, "retire_catalog()", "retire_document_plans()", "send_replace(generation)");
inOrder(creation, "capture_current_catalog()", "bind_catalog_creation_authority(&state)");
inOrder(upload, "catalog_current.retain", "payload().await.put", "bind_space_payload", "CommittedUploadGuard { _catalog: catalog, _frontier: guard }");
inOrder(socket, "let (response, commit)=original_upload.handle", "if commit.is_none()", "encode_upload_server", "sender.send", "drop(commit)");
assert(socket.includes("catalog_current.changed_from"));
inOrder(watch, "let candidate_progress = StartupProgressCellV1::default()", "current_pointer_token()", "prepare_changed_current", "&candidate_progress.catalog", "prepare_generation(previous.clone()", "prepared.fence", "publisher.claim", "fenced.commit", "admit_generation", "lease.publish", "drop(committed)");
inOrder(boot, "into_catalog_owned_state", "tokio::spawn(catalog_refresh::watch_catalog", "drain_current(&current)", "admit_transition(previous, generation)", "catalog_refresh.abort()", "runs_are_parked()", "close_parked()", "close_unpublished()");
inOrder(inference, "generation.gis_binding()", "generation.artifact_authority()", "self.owner.get_or_try_init", "owner.bind(binding.clone()", "owner.try_pause_runs()", "captured_inference_catalog_authority(current)", "owner.drain_idle_documents(runtime, authority)", "admit_transition", "owner.try_park()", "pause.commit()", "owner.ensure_runs_open()");
inOrder(readiness, "catalog_current.snapshot()", "with_live_catalog");

console.log("Hub catalog ownership, write fencing, and document grant retirement are wired");

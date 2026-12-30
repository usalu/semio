import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parse } from "smol-toml";
import { expandPluginRegistry, onDemandPluginEntries } from "@semio-tech/framework-kernel";
import { runtimeComponentClosure } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";
import fixture from "./🔣️.json" with { type: "json" };

const descriptor = JSON.parse(readFileSync(fixture.ownerDescriptor, "utf8"));
assert.ok(descriptor.manifest.apps.some((app: {id: string}) => app.id === fixture.surface));
const activation = descriptor.activationEvents.find((event: {onArtifactKind?: {kind: string}}) => event.onArtifactKind?.kind === fixture.artifactKind);
assert.ok(activation);
const routedEvent = `on-artifact-kind:${activation.onArtifactKind.kind}`;
assert.equal(routedEvent, fixture.event);
const entries = Object.entries(fixture.manifests).map(([pluginId, path]) => {
  const manifest = parse(readFileSync(path, "utf8")) as any;
  assert.equal(manifest.package.metadata.component.package, `semio:${pluginId}`);
  const meta = manifest.package.metadata.semio;
  return { pluginId, moduleUrl: `/${pluginId}`, dependsOn: meta["depends-on"] ?? [], dependencies: (meta["depends-on"] ?? []).map((id: string) => ({ pluginId: id })), consumes: meta.consumes ?? [], contributes: meta.contributes ?? [], activationEvents: pluginId === "stdio-binary" ? [routedEvent] : [] };
});
assert.deepEqual(runtimeComponentClosure(entries, [{ id: fixture.root, appScoped: true }]), fixture.release);
const boot = expandPluginRegistry(entries, fixture.root);
assert.deepEqual(boot.map(entry => entry.pluginId), fixture.boot);
assert.deepEqual(onDemandPluginEntries(entries, boot).map(entry => entry.pluginId), fixture.deferred);
const assembly = readFileSync(fixture.ownerAssembly, "utf8");
assert.match(assembly, /builder\.host_artifact\(semio_s_artifact_stdio_epw::declaration\(semio_s_artifact_stdio_epw::definition\(\)\?/u);
assert.match(assembly, /builder\.activation\(ActivationEvent::OnArtifactKind\s*\{\s*kind:\s*semio_s_artifact_stdio_epw::artifact_kind\(\)\.id\s*\}\)/u);
console.log("Energy packages the EPW owner but activates it only on demand");

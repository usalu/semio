/** 🐚️ The real React shell with the Note manifest and a stand-in for the Note program, so that a gateway can drive the shell without built plugins. */
import "@page/os/🔨️modules/📺️renderer/🧑‍🎨engine/🎨️.css";
import { createRoot } from "react-dom/client";
import accessPolicy from "@semio-tech/framework-os/modules/directory/access-policy.json";
import { directoryAccessPermits, parseDirectoryAccessPolicyV1 } from "@semio-tech/framework-os/modules/directory/access-policy/schema";
import { UI_OPERATION_REVEAL_DELAY_V1 } from "@semio-tech/framework-os/config/schema";
import { UI_PREFERENCE_MUTATION_KEYS, uiPreferenceMutationDataClassV1 } from "@semio-tech/framework-os/config/schema/mutations";
import { FrameworkOsShell } from "@semio-tech/framework-renderer-react";
import { bootstrapElementsSurfaceChromeDocument } from "@semio-tech/ui-react";
import { createShellArtifactAccessV1 } from "@page/os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗿️artifact-access-port/🟦️.ts";

const policy = parseDirectoryAccessPolicyV1(accessPolicy);
const absent = () => { throw new Error("this page has no built plugin modules"); };
const catalog = { plugins: [], extensions: [], hosts: [], playgrounds: [], moduleUrl: absent, extensionModuleUrl: absent };
const worker = () => Object.assign(new EventTarget(), { onmessage: null, postMessage() {}, terminate() {} }) as unknown as Worker;
const hostPorts = {
  artifactAccess: createShellArtifactAccessV1,
  documentAccess: { permitsDocumentWrite: (role: string) => directoryAccessPermits(policy, [role] as never, "document.write") },
  operationRevealDelay: UI_OPERATION_REVEAL_DELAY_V1,
  preferenceVocabulary: { knows: (name: string) => name in UI_PREFERENCE_MUTATION_KEYS, keyOf: (mutation: { mutation: string }) => (UI_PREFERENCE_MUTATION_KEYS as Record<string, unknown>)[mutation.mutation], dataClassOf: uiPreferenceMutationDataClassV1 },
};

bootstrapElementsSurfaceChromeDocument("system");
createRoot(document.getElementById("root")!).render(
  <FrameworkOsShell catalog={catalog as never} plugins={[{ pluginId: "note", moduleUrl: "/stand-in/plugin.js" }] as never} ownsPage suppressAutoIntroduction backboneWorkerFactory={worker} hostPorts={hostPorts as never} />,
);

/** 🩹️ Runs shell tests while modules of another machine's unpublished change are still absent, with those two imports stubbed in memory. */
import { plugin } from "bun";
import { describe, expect, test } from "bun:test";
import { resolve } from "node:path";

const elements = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const answer = "const answerGuestBlob: any = () => undefined, guestBlobStore: any = () => undefined; type GuestBlobEffect = any;";
const route = 'const MEDIA_CLIPBOARD_BYTES_ARG = "", MEDIA_CLIPBOARD_TYPES_ARG = "", MEDIA_SNIFF_BYTES_V1 = 0, mediaPortsV1: any = () => [], routeMediaFileV1: any = () => undefined; type MediaPortCommandV1 = any; type MediaPortV1 = any;';
plugin({
  name: "unpublished-stubs",
  setup(build) {
    build.onLoad({ filter: /🧱️elements\/.*\.tsx?$/u }, async (args) => {
      const contents = (await Bun.file(args.path).text()).split("\n").map((line) => !line.startsWith("import") ? line : line.includes("runtime-singletons/guest-blob-effect.ts\"") ? answer : line.includes("\"./🧭️route/🟦️.ts\"") && args.path.includes("media-clipboard") ? route : line).join("\n");
      return { contents, loader: args.path.endsWith("x") ? "tsx" : "ts" };
    });
  },
});
await import(resolve(elements, "🏛️ShellHost/🧱️built-node-stores/window-heads.test.ts"));
await import(resolve(elements, "🏛️ShellHost/⚡️host-effects/document-load-wiring.test.ts"));
await import(resolve(elements, "🏛️ShellHost/⚡️host-effects/📥️document-load-effects/host-outcome.test.ts"));

const tests = resolve(elements, "../🧪️tests");
const only = (names: readonly string[]) => Object.assign((name: string, run: () => unknown) => { if (names.includes(name)) test(name, run as () => Promise<void>); }, {});
const { wireExtensionInvocation } = await import(resolve(elements, "../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts"));
const identity = await import(resolve(tests, "📬️extension-invocation-wire/🔖️identity-and-wire-decoding/🟦️.tsx"));
identity.registerIdentityAndWireDecodingTests({ wireExtensionInvocation, describe, expect, it: only(["rejects narrowed, exhausted or malformed request identities", "reserves request id zero for notifications, which alone may leave the extension unnamed"]) });
const pages = await import(resolve(tests, "📃️typed-operation-pages/🟦️.tsx"));
await pages.registerTypedOperationPagesTests({ describe, expect, it: only(["forwards an exact Wgpu bridge cancellation to the archive signal"]) }, {});
await import(resolve(elements, "../🎯️targets/🧊️wgpu/🐚️plugin-bridge/📥️operation-document-load/host-cancel.test.ts"));
await import(resolve(elements, "🏛️ShellHost/⚡️host-effects/🟦️.test.ts"));
await import(resolve(elements, "🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🎯️end-to-end.test.ts"));

import {it,expect} from "vitest";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
it("localizes media input only",async()=>{const {commandStallOperationLabelV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/⏱️command-stall/🟦️.ts")).href);expect(commandStallOperationLabelV1("media-in","en")).toBe("Importing media");expect(commandStallOperationLabelV1("media-in","de")).toBe("Medien importieren");expect(commandStallOperationLabelV1("config-command","en")).toBeNull()});

import base from "../../../../../../../.storybook/🧪️tests/🧪️browser-runner/🟦️.ts";
import { resolve } from "node:path";

type Project = { use?: Record<string, unknown> };
const projects = ((base as { projects?: Project[] }).projects ?? []).map((project) => ({ ...project, use: { ...project.use, channel: "chrome" } }));

export default { ...base, testDir: resolve(import.meta.dirname, "../../../../../../../✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎨️storybook-renderer"), testMatch: ["🟦️.ts"], projects };

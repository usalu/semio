import { plugin } from "./ifc-earlier-private-label-shadow.ts";
Bun.plugin(plugin);
await import("./ifc-earlier-tag-worker.test.ts");

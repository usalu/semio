import { EventEmitter } from "node:events";
import type { BrowserType } from "playwright";
import { launchPackedBrowserV1 } from "./wfc-packed-launch.ts";

const engine = { executablePath: () => "/firefox", launch: async (options: { env: Record<string, string> }) => { console.log(options.env.MOZ_APP_DATA); return new EventEmitter(); } } as unknown as BrowserType;
await launchPackedBrowserV1(engine, "firefox", "darwin");

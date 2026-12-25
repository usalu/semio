/** 🎚️ A program that declares no memory gets all its device class allows. */
import { describe, expect, it } from "vitest";
import { ActivationRegistry } from "../../../../../../../../../🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts";

describe("guest memory", () => {
  it("is 2 GiB on a desktop, 1 GiB on a tablet and 512 MiB on a phone for a program that declares nothing", () => {
    const granted = (device: "desktop" | "tablet" | "mobile") => ActivationRegistry.prototype.memoryGrantFor.call({ manifests: new Map(), memoryDevice: () => device }, "cad");
    expect([granted("desktop"), granted("tablet"), granted("mobile")]).toEqual([2 * 1024 ** 3, 1024 ** 3, 512 * 1024 ** 2]);
  });
});

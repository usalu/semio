import { isAbsolute, join, type PlatformPath } from "node:path";
import instance from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🧬️schema/🔣️.json" with { type: "json" };

/** 🧭️ Bounds the owned browser runtime and its longest natural-file and bridge paths. */
export function connectedRuntimePaths(
  root: string,
  path: Pick<PlatformPath, "join" | "isAbsolute"> = { join, isAbsolute },
): Readonly<{ data: string; bridge: string; vite: string }> {
  const policy = instance.definitions.DataPolicy.const;
  if (!path.isAbsolute(root)) throw Error("Absolute connected runtime root required");
  const data = path.join(root, "d");
  const bridge = path.join(root, "a");
  const vite = path.join(root, "v");
  const paths = [
    data + policy.documentSuffix,
    path.join(bridge, "sessions", ".4294967295.ffffffff-ffff-ffff-ffff-ffffffffffff.tmp"),
    path.join(bridge, "offers", "4294967295.json.partial"),
  ];
  if (paths.some(value => value.length > policy.maximumPathLength || Buffer.byteLength(value, "utf8") > policy.maximumPathLength)) {
    throw Error("Connected runtime path exceeds storage headroom");
  }
  return Object.freeze({ data, bridge, vite });
}

import { readFileSync } from "node:fs";
const retired = "semio-framework-value-native-decoding-retirement";
for (const path of Bun.argv.slice(2)) {
  const lock = Bun.TOML.parse(readFileSync(path, "utf8")) as { version: number; package: {name: string; dependencies?: string[]}[] };
  if (lock.version !== 4 || lock.package.length === 0 || lock.package.some(row => row.name === retired || row.dependencies?.some(dependency => dependency.split(" ")[0] === retired))) throw Error("Invalid ownership in " + path);
  console.log(path + " " + lock.package.length + " packages");
}

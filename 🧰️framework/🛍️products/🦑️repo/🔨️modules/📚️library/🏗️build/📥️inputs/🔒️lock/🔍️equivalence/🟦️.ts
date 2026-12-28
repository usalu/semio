import { parseTomlV1 } from "../../../../../../../../🔨️modules/⚙️runtime/🪶️portable/📄️toml/🟦️.ts";
import { cargoLockClosure, cargoLockIdentity, type CargoLockPackageV1 } from "../🟨️.mjs";

const packageFields = new Set(["name", "version", "source", "checksum", "dependencies"]);
const maximumLockCharacters = 8 * 1024 * 1024;

function checkedPackage(value: unknown): value is CargoLockPackageV1 {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const { name, version, source, checksum, dependencies } = value as Record<string, unknown>;
  return Object.keys(value).every(key => packageFields.has(key))
    && typeof name === "string" && /^[A-Za-z0-9_-]+$/u.test(name)
    && typeof version === "string" && /^[0-9A-Za-z.+-]+$/u.test(version)
    && (source === undefined || (typeof source === "string" && source.length > 0))
    && (checksum === undefined || (typeof checksum === "string" && /^[a-f0-9]{64}$/u.test(checksum)))
    && (dependencies === undefined || (Array.isArray(dependencies)
      && dependencies.every(dependency => typeof dependency === "string")
      && new Set(dependencies).size === dependencies.length));
}

function selectedPackages(text: string, rootPackageName: string): string | undefined {
  const { version, package: packages, ...extra } = parseTomlV1(text);
  if (version !== 4 || Object.keys(extra).length > 0 || !Array.isArray(packages) || !packages.every(checkedPackage)) return;
  if (new Set(packages.map(cargoLockIdentity)).size !== packages.length) return;
  return JSON.stringify(cargoLockClosure({ version, package: packages }, [{ name: rootPackageName }]));
}

/** 🔐 Compares the complete locked resolution reachable from one selected workspace package. */
export function cargoLockReachableEquivalentV1(referenceLock: string, liveLock: string, rootPackageName: string): boolean {
  if (referenceLock.length > maximumLockCharacters || liveLock.length > maximumLockCharacters) return false;
  try {
    const reference = selectedPackages(referenceLock, rootPackageName);
    return reference !== undefined && reference === selectedPackages(liveLock, rootPackageName);
  } catch {
    return false;
  }
}

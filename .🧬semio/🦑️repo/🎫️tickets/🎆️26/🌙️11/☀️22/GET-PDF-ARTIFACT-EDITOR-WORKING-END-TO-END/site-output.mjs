import { existsSync, lstatSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const marker = ".semio-pdf-site", owner = "semio-pdf-site/v1\n";

/** 🛡️ Restricts an output to a direct, owned child of the generated directory. */
export function siteOutput(generated, name, building) {
  if (!/^[a-zA-Z0-9][a-zA-Z0-9_-]*$/u.test(name)) throw new Error("Invalid PDF_SITE_NAME");
  if (lstatSync(generated).isSymbolicLink() || !lstatSync(generated).isDirectory()) throw new Error("Generated directory must be a physical directory");
  const root = realpathSync(generated), site = join(root, name);
  if (existsSync(site) || (() => { try { return lstatSync(site).isSymbolicLink(); } catch { return false; } })()) {
    const stat = lstatSync(site);
    if (stat.isSymbolicLink() || !stat.isDirectory() || realpathSync(site) !== site) throw new Error("Site output must be a physical directory");
    if (building) {
      const path = join(site, marker);
      if (!existsSync(path) || lstatSync(path).isSymbolicLink() || !lstatSync(path).isFile() || readFileSync(path, "utf8") !== owner) throw new Error("Existing site output is not owned by this builder");
    }
  }
  return site;
}

/** 🏷️ Marks a completed site as owned by this builder. */
export function markSiteOutput(site) { writeFileSync(join(site, marker), owner); }

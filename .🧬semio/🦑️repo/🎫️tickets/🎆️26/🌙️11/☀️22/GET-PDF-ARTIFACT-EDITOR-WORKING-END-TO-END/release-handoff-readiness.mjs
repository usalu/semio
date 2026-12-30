import { lstat, realpath } from "node:fs/promises";
import { basename, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { reconcile } from "./reconcile-pages-acceptance.mjs";
import { readStaticRelease } from "./static-release-authority.mjs";
import { publishVerifiedReceipt } from "./static-site-seal.mjs";

const sha = value => typeof value === "string" && /^[0-9a-f]{64}$/u.test(value);

/** 🧾 Produces a deterministic receipt only after two matching complete reconciliations. */
export async function makeReceipt(request, { reconcile, verify, publish }) {
  async function measure() {
    const result = await reconcile(request.release, request.site, request.prefix);
    if (!result?.pass || result.release !== request.release || !Array.isArray(result.groups) || !result.groups.length ||
        result.groups.some(group => group.pass !== true)) throw new Error("Acceptance did not pass");
    const identity = await verify(result.site);
    if (!sha(identity.captureSha256) || !sha(identity.component) || !sha(identity.sha256) ||
        result.componentSha256 !== identity.component || result.siteSha256 !== identity.sha256) {
      throw new Error("Acceptance and release authority do not identify the same candidate");
    }
    return { result, identity };
  }
  const first = await measure();
  const second = await measure();
  if (JSON.stringify(first) !== JSON.stringify(second)) throw new Error("Acceptance or candidate changed before handoff");
  const receipt = {
    schema: "semio.pdf.pages-release-handoff/v1",
    release: request.release,
    site: second.result.site,
    prefix: request.prefix,
    captureSha256: second.identity.captureSha256,
    componentSha256: second.identity.component,
    siteSha256: second.identity.sha256,
    groups: second.result.groups,
  };
  await publish(request.output, receipt);
  return receipt;
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [release, site, prefix, extra] = process.argv.slice(2);
  if (extra || !/^[a-z][a-z0-9-]{0,40}$/u.test(release ?? "") ||
      !/^[a-z][a-z0-9-]{0,14}$/u.test(site ?? "") || !/^[a-z][a-z0-9-]{0,16}$/u.test(prefix ?? "")) {
    throw new Error("Usage: release-handoff-readiness.mjs <capture> <site> <run-prefix>");
  }
  const parent = fileURLToPath(new URL(".", import.meta.url));
  const generated = join(parent, "🗑️generated");
  if (!(await lstat(generated)).isDirectory() || await realpath(generated) !== join(await realpath(parent), "🗑️generated")) {
    throw new Error("Expected the physical ticket generated directory");
  }
  const sitePath = await realpath(join(generated, site));
  const output = join(generated, release + "-" + prefix + "-handoff.json");
  const receipt = await makeReceipt({release, site, prefix, output}, {
    reconcile,
    verify: async actualSite => {
      if (actualSite !== sitePath) throw new Error("Acceptance site differs from requested candidate");
      return readStaticRelease({
        site: sitePath,
        capture: join(generated, release + ".json"),
        proof: join(generated, release + "-coreproof.json"),
        seal: join(generated, release + "-site-seal.json"),
      });
    },
    publish: publishVerifiedReceipt,
  });
  console.log(JSON.stringify({ output: basename(output), ...receipt }, null, 2));
}

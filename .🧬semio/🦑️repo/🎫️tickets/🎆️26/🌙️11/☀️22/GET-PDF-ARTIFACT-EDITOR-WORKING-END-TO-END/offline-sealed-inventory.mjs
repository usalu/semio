import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { assetPath, makeManifest } from "./offline-manifest.mjs";
import { receiptAliases } from "./offline-receipt-alias.mjs";
import { staticPath } from "./offline-worker-draft.mjs";
import { verifySiteSeal } from "./static-site-seal.mjs";

const hex = /^[a-f0-9]{64}$/u;
const coreName = /^[a-zA-Z0-9_-]+\.core\d*\.wasm\.gz\.bin$/u;
const origin = "https://pdf.inventory.invalid";
const receiptName = "🧾️receipt.json";
const order = (a, b) => a.url < b.url ? -1 : a.url > b.url ? 1 : 0;
const digest = value => createHash("sha256").update(value).digest("hex");
const encodePath = path => "/" + path.split("/").map(encodeURIComponent).join("/");

/** 🧬️ Join the existing static inventory to the release's exact editor receipt and core URLs. */
export async function makeSealedOfflineInventory(site, siteSeal, coreProof) {
  if (siteSeal?.site !== basename(site) || coreProof?.schema !== "semio.pdf.pages-core-proof/v1" ||
      coreProof.captureSha256 !== siteSeal.captureSha256 || !hex.test(coreProof.componentSha256)) {
    throw new Error("Offline inventory requires matching static release seals");
  }
  const directory = assetPath(coreProof.directory);
  if (!directory.startsWith("🔌️plugin-modules/") || directory.split("/").length !== 2 ||
      "/" + directory !== coreProof.directory) throw new Error("Invalid editor module directory");
  const prefix = encodePath(directory) + "/";
  const fromProof = Object.entries(coreProof.files ?? {});
  if (!fromProof.length || fromProof.some(([name]) => !coreName.test(name))) throw new Error("Invalid core proof paths");
  await verifySiteSeal(site, coreProof.captureSha256, siteSeal);

  const runtime = await makeManifest(site);
  const assets = [...runtime.assets];
  const cores = assets.filter(({ url }) => url.startsWith(prefix) && coreName.test(url.slice(prefix.length)));
  const byUrl = new Map(cores.map(asset => [asset.url, asset]));
  if (fromProof.length !== cores.length || fromProof.some(([name, row]) => {
    const asset = byUrl.get(prefix + name);
    return asset?.sha256 !== row?.sha256 || asset?.length !== row?.bytes || !asset;
  })) throw new Error("Editor core proof and runtime inventory disagree");

  const receipt = siteSeal.editorModule?.[receiptName];
  if (!receipt || !hex.test(receipt.sha256) || receipt.bytes <= 0 || receipt.bytes > 65536) {
    throw new Error("Editor receipt is absent from the static seal");
  }
  const receiptBytes = await readFile(join(site, directory, receiptName));
  const receiptAsset = { url: prefix + encodeURIComponent(receiptName), length: receipt.bytes, sha256: receipt.sha256 };
  const policy = receiptAliases({ origin, receipt: receiptAsset, receiptBytes, cores });
  const parsed = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(receiptBytes));
  if (parsed.wasmSha256 !== coreProof.componentSha256) throw new Error("Editor receipt and component proof disagree");
  assets.push(receiptAsset);
  assets.sort(order);
  if (assets.some((asset, index) => !staticPath(asset.url) || (index > 0 && asset.url === assets[index - 1].url))) {
    throw new Error("Invalid or duplicated runtime asset");
  }
  const coreRoutes = cores.map(({ url }) => ({ asset: url, request: url + "?h=" + policy.componentTag }));
  await verifySiteSeal(site, coreProof.captureSha256, siteSeal);
  const content = {
    schema: "semio.pdf.offline-release-inventory/v1",
    siteSha256: siteSeal.sha256,
    captureSha256: coreProof.captureSha256,
    componentSha256: coreProof.componentSha256,
    assets,
    coreRoutes,
  };
  return { ...content, generation: digest(JSON.stringify(content)) };
}

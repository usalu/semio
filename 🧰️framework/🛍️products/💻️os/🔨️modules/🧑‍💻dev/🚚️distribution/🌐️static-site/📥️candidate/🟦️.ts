import { createHash } from "node:crypto";
import { mkdir, readFile, rm } from "node:fs/promises";
import { dirname, join, relative, resolve, sep } from "node:path";
import { distributionFileWitness } from "../../📥️source/🟦️.ts";
import { withViteArtifactV1, viteStorageLayoutV1 } from "@semio-tech/repo-lib/dev";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {requireNativeSiteGenerationsV1,type NativeSiteGenerationsV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1, withArtifactDestinationTaskV1, withRepositoryArtifactGroupV1, withRepositoryArtifactGroupTaskV1, artifactsStorageSchema, type RepositoryArtifactV1, type ArtifactDestinationV1 } from "@semio-tech/repo-lib/artifacts";
import { isNativePagesVariantV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { loadDevContribution, resolveDevContributionFile } from "../../../🧩️contribution/📥️loading/🟦️.ts";
import { publishSiteV1, readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../🌐️site/📤️publication/🟦️.ts";
import { requirePinnedLocalSiteSelectionV1, type PinnedLocalSiteSourceV1 } from "../../../../🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts";
import type { PlaygroundSiteV1 } from "../../../🌐️site/📄️pages/🟦️.ts";
import { selectSiteEditorV1 } from "./🧭️editor/🟦️.ts";
import { verifyNativeViteCoresV1, type NativeCoreObservationV1 } from "../🧬️core-binding/🟦️.ts";
import { verifyLocalSiteStartupV1, verifyPublishedLocalSiteStartupV1, type LocalSiteStartupRowV1 } from "../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🚀️startup/🟦️.ts";
import { prepareReleaseV1, releaseSiteV1, withReleaseHeldLicencesV1 } from "../../🏷️release/🟦️.ts";
import { verifyDrawViteSourcesV2, verifyDrawViteStartupV2 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧾️vite-source/🟦️.ts";

export type NativePagesReleaseV1 = Readonly<{ cores: readonly NativeCoreObservationV1[]; startup: readonly LocalSiteStartupRowV1[] }>;


/** 🧾️ Exact verified candidate files, including its own pinned site receipt. */
export type LocalBundleSiteCandidateV1 = Readonly<{ path: string; receiptSha256: string; files: readonly Readonly<{ path: string; bytes: number; sha256: string }>[]; recheck(): Promise<void> }>;

type CandidateOptionsV1=Readonly<{workspace:string;variant:string;contribution:string;invocation:ScriptInvocation;scratch:ArtifactDestinationV1}>;
type ViteScopeV1=<T>(control:ResourceLeaseControl,body:(artifact:RepositoryArtifactV1)=>Promise<T>)=>Promise<T>;

/** 📦️ A verified candidate lives only while its caller's original scratch task remains active. */
export function withLocalBundleSiteCandidateV1<T>(options:CandidateOptionsV1,consume:(candidate:LocalBundleSiteCandidateV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 return withLocalSiteCandidateV1(options,consume,(control,body)=>withViteArtifactV1(options.workspace,"release",`os-dev:local-bundle:${options.variant}:react`,options.invocation,control,body));
}

/** 🎫️ Consumes the exact native Vite generation while its publication proof and group remain held. */
export function withNativeLocalSiteCandidateV1<T>(options:CandidateOptionsV1&Readonly<{expectedVitePath:string;generations:NativeSiteGenerationsV1;source:Pick<PinnedLocalSiteSourceV1,"lane">;pages?:NativePagesReleaseV1}>,consume:(candidate:LocalBundleSiteCandidateV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 if (!options.source) throw Error("Native site candidate requires its frozen source");
 return withLocalSiteCandidateV1(options,consume,(control,body)=>withRepositoryCacheStoreV1(options.workspace,"products",options.invocation,control,(store,phase)=>{
  const owner=`os-dev:local-site:${options.variant}:react`,path=viteStorageLayoutV1(store.root,"release",owner).output,policy=artifactsStorageSchema.definitions.Protocol.const;
  if(path!==options.expectedVitePath)throw Error("Exact native Vite output path required");
  const generations=requireNativeSiteGenerationsV1(options.generations,options.invocation,[{path,owner}]);
  const requests=[{version:1 as const,path,owner,maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles}];
  return withRepositoryArtifactGroupV1({workspace:options.workspace,invocation:options.invocation,storage:store.storage,control:store.control,phaseControl:phase,requests,retainFileDigests:true},async group=>generations.use(group,()=>withRepositoryArtifactGroupTaskV1(group,options.invocation,async held=>{
   const artifact=held.artifacts[0];if(held.artifacts.length!==1||!artifact||artifact.path!==path||artifact.owner!==owner)throw Error("Exact native Vite artifact required");
   await held.recheck();const result=await body(artifact);await artifact.recheck();await held.recheck();return result;
  })));
 }));
}

async function withLocalSiteCandidateV1<T>(options:CandidateOptionsV1&{source?:Pick<PinnedLocalSiteSourceV1,"lane">;pages?:NativePagesReleaseV1},consume:(candidate:LocalBundleSiteCandidateV1,control:ResourceLeaseControl)=>Promise<T>,withVite:ViteScopeV1):Promise<T> {
  const { workspace, variant, contribution: declaration, invocation, scratch } = options;
  if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(variant) || variant.length > 64 || typeof consume !== "function") throw Error("A selected local-site consumer is required");
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (!sameCallerCheckoutV1(authority.original, workspace) || authority.sourceRoot !== resolve(workspace) || authority.original.buildMode !== "release") throw Error("Live release local-site Original required");
  return withArtifactDestinationTaskV1(scratch, invocation, async sink => {
    if (sink.workspace !== workspace || sink.mode !== "release") throw Error("Matching release scratch required");
    const pinned = options.source && requirePinnedLocalSiteSelectionV1(invocation, { lane: options.source.lane, control: sink.control });
    if (options.source && !pinned) throw Error("Native site candidate requires its frozen source");
    const sourceRoot = pinned?.sourceRoot ?? workspace;
    const contributionFile = resolveDevContributionFile(sourceRoot, declaration);
    const contributionBytes = await readFile(contributionFile, { signal: sink.control.signal });
    const contribution = loadDevContribution(sourceRoot, { devContribution: declaration });
    if (!contribution?.site) throw Error("An authored local-site contribution is required");
    const siteFile = resolveDevContributionFile(sourceRoot, contribution.site, contribution.ownerRoot);
    const siteBytes = await readFile(siteFile, { signal: sink.control.signal });
    const site = selectSiteEditorV1(JSON.parse(siteBytes.toString("utf8")) as PlaygroundSiteV1, variant);
    const adjacent = (name: string): string => {
      if (typeof name !== "string" || !name || /^[A-Za-z]:/u.test(name) || /[\\\x00-\x1f]/u.test(name) || name.split("/").some(part => !part || part === "." || part === "..")) throw Error("Invalid adjacent site asset");
      return relative(sourceRoot, resolve(dirname(siteFile), name)).split(sep).join("/").normalize("NFC");
    };
    const coordinates = [...new Set([declaration, contribution.site, adjacent(site.icon), ...site.editors.map(editor => adjacent(editor.picture))])];
    const observe = async () => {
      const rows = [];
      for (const coordinate of coordinates) {
        sink.control.signal.throwIfAborted();
        rows.push(await distributionFileWitness(resolveDevContributionFile(sourceRoot, coordinate, contribution.ownerRoot), coordinate));
      }
      sink.control.signal.throwIfAborted();
      return rows;
    };
    const pages = options.pages;
    const pagesVariant = isNativePagesVariantV1(variant) ? variant : undefined;
    if (pages && (!pinned || !pagesVariant)) throw Error("A witnessed native Pages release is required");
    const releaseSite = pages && pagesVariant ? releaseSiteV1(pagesVariant) : undefined;
    const releaseSiteFile = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🪪️site/🔣️.json";
    const releaseCoordinates = releaseSite ? [releaseSiteFile, ...(releaseSite.social ? [releaseSite.social.source] : []), ...(releaseSite.icons ?? []).map(icon => icon.source)] : [];
    const observeRelease = () => Promise.all(releaseCoordinates.map(coordinate =>
      distributionFileWitness(resolveDevContributionFile(sourceRoot, coordinate), coordinate)));
    const releaseWitness = await observeRelease();
    if (releaseSite) {
      const declared = JSON.parse(await readFile(resolveDevContributionFile(sourceRoot, releaseSiteFile), "utf8"));
      if (JSON.stringify(declared[variant]) !== JSON.stringify(releaseSite)) throw Error("Release site declaration differs from held source");
    }
    const witness = await observe(), digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
    if (witness.find(row => row.path === declaration)?.sha256 !== digest(contributionBytes) || witness.find(row => row.path === contribution.site)?.sha256 !== digest(siteBytes)) throw Error("Site source changed during admission");
    const verifySources = async () => { if (JSON.stringify(await observeRelease()) !== JSON.stringify(releaseWitness)) throw Error("Release site source changed during candidate"); if (JSON.stringify(await observe()) !== JSON.stringify(witness)) throw Error("Site source changed during candidate"); };
    const path = join(sink.directory, "candidate");
    await mkdir(path);
    try {
      const stage = async (licences?: readonly { title: string; file: string }[]) => withVite(sink.control, async artifact => {
        const signal = AbortSignal.any([sink.control.signal, artifact.control.signal]);
        if (pages && pagesVariant && releaseSite) {
          if (!artifact.fileBytes || !artifact.fileDigests) throw Error("Held Vite file digests required");
          if (!licences) throw Error("Held release licences required");
          const cores = await verifyNativeViteCoresV1({ root: artifact.path, files: artifact.files, fileBytes: artifact.fileBytes!, fileDigests: artifact.fileDigests! }, pages.cores, signal);
          const startup = verifyLocalSiteStartupV1(pages.startup, { files: artifact.files, fileBytes: artifact.fileBytes, fileDigests: artifact.fileDigests });
          const before = await verifyDrawViteSourcesV2(workspace, artifact.path, signal, pagesVariant);
          const prepared = await prepareReleaseV1({ source: artifact.path, output: path, workspace: sourceRoot, site: releaseSite, kind: "release", licences, coreContent: cores, start: [...new Set([...startup, ...cores.map(row => row.path), ...before.startup.map(row => row.path)])], signal });
          verifyPublishedLocalSiteStartupV1(pages.startup, cores, prepared.release.files);
          verifyDrawViteStartupV2(prepared.release, before, await verifyDrawViteSourcesV2(workspace, artifact.path, signal, pagesVariant));
          await verifyNativeViteCoresV1({ root: artifact.path, files: artifact.files, fileBytes: artifact.fileBytes!, fileDigests: artifact.fileDigests! }, pages.cores, signal);
          await artifact.recheck();
          await verifySources();
          await prepared.publishReceipt(signal);
        } else await publishSiteV1({ buildOutput: artifact.path, sourceFiles: artifact.files, sourceArtifactOwner: artifact.owner, stagingRoot: sink.directory, siteRoot: dirname(siteFile), site, destination: path, assetRoot: sourceRoot, signal });
        await artifact.recheck();
      await verifySources();
      const receipt = await readFile(join(path, SITE_MANIFEST), { signal: sink.control.signal });
      const receiptSha256 = createHash("sha256").update(receipt).digest("hex");
      const view = await readSitePromotionCandidateV1(path, receiptSha256, sink.control.signal);
      const files = Object.freeze([...view.files.map(file => Object.freeze({ ...file })), Object.freeze({ path: SITE_MANIFEST, bytes: receipt.length, sha256: receiptSha256 })]);
      const recheck = async () => {
        await verifySources();
        const actual = await readSitePromotionCandidateV1(path, receiptSha256, sink.control.signal);
        if (JSON.stringify(actual.files) !== JSON.stringify(view.files)) throw Error("Candidate roster changed");
        await verifySources();
      };
      const result = await consume(Object.freeze({ path, receiptSha256, files, recheck }), sink.control);
      await recheck();
      await artifact.recheck();
      return result;
      });
      return options.pages ? await withReleaseHeldLicencesV1(workspace, variant, invocation, stage) : await stage();
    } finally { await rm(path, { recursive: true, force: true }); }
  });
}

import { join } from "node:path";
import { withLocalSiteSessionV1 } from "../../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts";
import { withArtifactScratchV1, withRepositoryArtifactDestinationV1, stageRepositoryArtifacts, readNativeCallerAuthorityV1, withRepositoryArtifactGroupV1, withRepositoryArtifactGroupTaskV1, artifactsStorageSchema } from "@semio-tech/repo-lib/artifacts";
import { viteStorageLayoutV1 } from "@semio-tech/repo-lib/dev";
import { withRepositoryCacheStoreV1 } from "@semio-tech/repo-lib/storage";
import { readSitePromotionCandidateV1 } from "../../../🌐️site/📤️publication/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withLocalBundleSiteCandidateV1, withNativeLocalSiteCandidateV1, type LocalBundleSiteCandidateV1, type NativePagesReleaseV1 } from "../📥️candidate/🟦️.ts";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {nativeBrowserSiteSelectionV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts";
import type {NativeSiteGenerationsV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts";
import type {PinnedLocalSiteSourceV1} from "../../../../🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts";
import type {ArtifactDestinationV1} from "@semio-tech/repo-lib/artifacts";

/** 📤️ Publishes the exact held local bundle as a digest-addressed candidate for independent verification. */
export function stageLocalSiteCandidateV1(workspace:string,variant:string,invocation:ScriptInvocation){
 return stageSiteCandidateV1(workspace,variant,invocation,undefined,(scratch,contribution,consume)=>withLocalBundleSiteCandidateV1({workspace,variant,contribution,invocation,scratch},consume));
}

/** 🎫️ Stages only the exact Vite generation published by this native site invocation. */
export function stageNativeLocalSiteCandidateV1(workspace:string,variant:string,invocation:ScriptInvocation,control:ResourceLeaseControl,expectedVitePath:string,generations:NativeSiteGenerationsV1,source:Pick<PinnedLocalSiteSourceV1,"lane">,pages?:NativePagesReleaseV1){
 requireIssuedResourceControlInvocationV1(control,invocation);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),args=(authority.original as {arguments?:unknown}).arguments;
 const selected=Array.isArray(args)&&args.every(value=>typeof value==="string")?nativeBrowserSiteSelectionV1(args):undefined;
 if(authority.role!=="build-orchestration"||authority.original.buildMode!=="release"||selected?.variant!==variant||Boolean(selected.pagesRelease)!==Boolean(pages))throw Error("Exact native site candidate selection required");
 return stageSiteCandidateV1(workspace,variant,invocation,control,(scratch,contribution,consume)=>withNativeLocalSiteCandidateV1({workspace,variant,contribution,invocation,scratch,expectedVitePath,generations,source,pages},consume));
}

type CandidateScopeV1=<T>(scratch:ArtifactDestinationV1,contribution:string,consume:(candidate:LocalBundleSiteCandidateV1,control:ResourceLeaseControl)=>Promise<T>)=>Promise<T>;
async function stageSiteCandidateV1(workspace:string,variant:string,invocation:ScriptInvocation,phase:ResourceLeaseControl|undefined,withCandidate:CandidateScopeV1){
  return withLocalSiteSessionV1(workspace, invocation, variant, (_session, projection, phase) => {
    const contribution = projection.playgrounds.find(row => row.variant === variant)?.devContribution;
    if (!contribution) throw Error("The selected local session has no development contribution");
    return withRepositoryCacheStoreV1(workspace, "products", invocation, phase, (products, productsPhase) => {
      const owner = `os-dev:local-site-candidate:${variant}:react`;
      const layout = viteStorageLayoutV1(products.root, "release", owner);
      return withArtifactScratchV1({ workspace, invocation, storage: products.storage, control: products.control, phaseControl: productsPhase, request: { version: 1, mode: "release", owner: `browser/local-site-candidate/${variant}` } }, scratch =>
        withCandidate(scratch, contribution, async (candidate, control) => {
          const directory = join(layout.output, candidate.receiptSha256);
          const files = new Map(candidate.files.map(({ path }) => [`candidate/${path}`, join(candidate.path, path)]));
          await candidate.recheck();
          await withRepositoryArtifactDestinationV1({ workspace, invocation, storage: products.storage, control: products.control, phaseControl: control, directory }, destination =>
            stageRepositoryArtifacts(destination, owner, files));
          const path = join(directory, "candidate"), policy = artifactsStorageSchema.definitions.Protocol.const;
          const requests = [{ version: 1 as const, path: directory, owner, maximumBytes: policy.maximumOutputBytes, maximumFiles: policy.maximumFiles }];
          return withRepositoryArtifactGroupV1({ workspace, invocation, storage: products.storage, control: products.control, phaseControl: control, requests, retainFileDigests: true }, group =>
            withRepositoryArtifactGroupTaskV1(group, invocation, async held => {
              const artifact = held.artifacts[0], expected = new Map(candidate.files.map(file => [`candidate/${file.path}`, file]));
              if (held.artifacts.length !== 1 || !artifact || artifact.path !== directory || artifact.owner !== owner || !artifact.fileDigests || !artifact.fileBytes ||
                  expected.size !== candidate.files.length || artifact.files.length !== expected.size || artifact.files.some(name => {
                    const file = expected.get(name);
                    return !file || artifact.fileDigests![name] !== file.sha256 || artifact.fileBytes![name] !== file.bytes;
                  })) throw Error("Published site candidate differs from held input");
              await held.recheck();
              await readSitePromotionCandidateV1(path, candidate.receiptSha256, held.control.signal);
              await candidate.recheck();
              await held.recheck();
              return { version: 1 as const, owner, variant, path, receiptSha256: candidate.receiptSha256 };
            }));
        }));
    });
  },phase);
}

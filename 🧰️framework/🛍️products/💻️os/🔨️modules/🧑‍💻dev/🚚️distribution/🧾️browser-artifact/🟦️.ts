import type {PublishedArtifactGenerationV1} from "@semio-tech/repo-lib/artifacts";

/** 🧾️ Encodes the generation observed under the original publication proof. */
export function browserArtifactRecordV1(generation:PublishedArtifactGenerationV1):string{
 return JSON.stringify({browserArtifact:{version:1,path:generation.path,owner:generation.owner,files:generation.files}});
}

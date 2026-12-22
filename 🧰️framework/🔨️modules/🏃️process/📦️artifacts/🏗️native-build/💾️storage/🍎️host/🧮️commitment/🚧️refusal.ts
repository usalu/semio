import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🧾️ What became of the target that already existed when a host commitment was asked: retired, or kept because an image is mounted, a live process holds it, its image custody is published or it is no retirable directory. */
export type HostCommitmentLeftoverV1 = "retired" | "mounted" | "held" | "published" | "kept";

export type HostCommitmentHolderV1=Readonly<{pid:number;command:string;ageSeconds:number;sources:readonly ("lease"|"lane"|"open")[]}>;
export type HostCommitmentHeldV1=Readonly<{verdict:"held";holders:readonly HostCommitmentHolderV1[];waitedMilliseconds:number}>;
export const HOST_COMMITMENT_HOLDERS_V1=Object.freeze(schema.$defs.Holders.const);
/** 🪧️ Names observed holders without granting authority over them. */
export function hostCommitmentHolderNoticeV1(path:string,holders:readonly HostCommitmentHolderV1[]):string{const named=holders.map(row=>`${row.pid} ${row.command} (${row.ageSeconds}s; ${row.sources.join(", ")})`).join(", ")||"unknown";return ["en","de"].map(language=>HOST_COMMITMENT_HOLDERS_V1.notice[language as "en"|"de"].replace("{path}",path).replace("{holders}",named)).join(" / ");}

/** 🚧️ The declared bilingual refusal of a host commitment whose target exists and stays: it names the path and why, so the dev acts on it instead of meeting an internal error.
 * @see ./🧬️schema/🔣️.json */
export class HostCommitmentTargetRefusedV1 extends Error {
 readonly texts: Readonly<{ en: string; de: string }>;
 readonly path: string;
 readonly reason: Exclude<HostCommitmentLeftoverV1, "retired">;
 constructor(path: string, input: Exclude<HostCommitmentLeftoverV1, "retired">|HostCommitmentHeldV1) {
  const reason=typeof input==="string"?input:input.verdict,row=schema.$defs.Refusal.const[reason],detail=typeof input==="string"?"":" "+hostCommitmentHolderNoticeV1(path,input.holders),texts=Object.freeze({en:row.en.replace("{path}",path)+detail,de:row.de.replace("{path}",path)+detail});
  super(texts.en);
  this.name = "HostCommitmentTargetRefused";
  this.texts = texts;
  this.path = path;
  this.reason = reason;
 }
}

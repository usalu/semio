import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🧾️ What became of the target that already existed when a host commitment was asked: retired, or kept because an image is mounted, a live process holds it, its image custody is published or it is no retirable directory. */
export type HostCommitmentLeftoverV1 = "retired" | "mounted" | "held" | "published" | "kept";

/** 🚧️ The declared bilingual refusal of a host commitment whose target exists and stays: it names the path and why, so the dev acts on it instead of meeting an internal error.
 * @see ./🧬️schema/🔣️.json */
export class HostCommitmentTargetRefusedV1 extends Error {
 readonly texts: Readonly<{ en: string; de: string }>;
 readonly path: string;
 readonly reason: Exclude<HostCommitmentLeftoverV1, "retired">;
 constructor(path: string, reason: Exclude<HostCommitmentLeftoverV1, "retired">) {
  const row = schema.$defs.Refusal.const[reason], texts = Object.freeze({ en: row.en.replace("{path}", path), de: row.de.replace("{path}", path) });
  super(texts.en);
  this.name = "HostCommitmentTargetRefused";
  this.texts = texts;
  this.path = path;
  this.reason = reason;
 }
}

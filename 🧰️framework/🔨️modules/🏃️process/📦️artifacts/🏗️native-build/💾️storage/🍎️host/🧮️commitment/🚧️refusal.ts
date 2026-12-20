import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🧾️ What became of the target that already existed when a host commitment was asked: retired, or kept because an image is mounted, a live process holds it, its image custody is published or it is no retirable directory. */
export type HostCommitmentLeftoverV1 = "retired" | "mounted" | "held" | "published" | "kept";

/** 🪪️ One live process that keeps a leftover target in use: its pid, why it holds it (the image lease, the storage mapping lease, a lane lock or an open file), its command line and since when, where known. */
export type HostCommitmentHolderV1 = Readonly<{ pid: number; role: keyof typeof schema.$defs.Holders.const.roles; command?: string; seconds?: number }>;

/** ⏳️ The verdict `held` with what the birth waited for and who still held the target when it gave up. */
export type HostCommitmentHeldV1 = Readonly<{ verdict: "held"; holders: readonly HostCommitmentHolderV1[]; waitedMilliseconds: number }>;

/** 🔤️ The bounds of the wait for a holder and the texts that name it. @see ./🧬️schema/🔣️.json */
export const HOST_COMMITMENT_HOLDERS_V1 = schema.$defs.Holders.const;

const fill = (template: string, values: Readonly<Record<string, string | number>>): string => template.replace(/\{([A-Za-z]+)\}/gu, (match, key: string) => key in values ? String(values[key]) : match);

/** 🗣️ Names the holders of a leftover target in one language: each by pid, command, role and age, or the declared sentence when nobody can be named. */
export function describeHostCommitmentHoldersV1(language: "en" | "de", holders: readonly HostCommitmentHolderV1[]): string {
 const texts = HOST_COMMITMENT_HOLDERS_V1;
 if (holders.length === 0) return texts.none[language];
 return holders.slice(0, texts.maximumHolders).map(holder => fill(texts.holder[language], { pid: holder.pid, role: texts.roles[holder.role][language], command: holder.command === undefined ? "" : fill(texts.command[language], { command: holder.command }), seconds: holder.seconds === undefined ? "" : fill(texts.seconds[language], { seconds: holder.seconds }) })).join(texts.separator[language]);
}

/** 📣️ The bilingual line a birth prints while it waits for the holder of a leftover target to end. */
export function hostCommitmentHolderNoticeV1(path: string, holders: readonly HostCommitmentHolderV1[]): string {
 const texts = HOST_COMMITMENT_HOLDERS_V1, seconds = Math.round(texts.waitMilliseconds / 1000);
 return (["en", "de"] as const).map(language => fill(texts.notice[language], { path, holders: describeHostCommitmentHoldersV1(language, holders), seconds })).join(" / ");
}

/** 🚧️ The declared bilingual refusal of a host commitment whose target exists and stays: it names the path and why, and for a target a live process still holds, who holds it and how long the birth waited, so the dev acts on it instead of meeting an internal error.
 * @see ./🧬️schema/🔣️.json */
export class HostCommitmentTargetRefusedV1 extends Error {
 readonly texts: Readonly<{ en: string; de: string }>;
 readonly path: string;
 readonly reason: Exclude<HostCommitmentLeftoverV1, "retired">;
 readonly holders: readonly HostCommitmentHolderV1[];
 readonly waitedMilliseconds: number;
 constructor(path: string, reason: Exclude<HostCommitmentLeftoverV1, "retired">, held?: HostCommitmentHeldV1) {
  const row = schema.$defs.Refusal.const[reason], holders = held?.holders ?? [], waitedMilliseconds = held?.waitedMilliseconds ?? 0;
  const text = (language: "en" | "de"): string => fill(row[language], { path, holders: describeHostCommitmentHoldersV1(language, holders), seconds: Math.round(waitedMilliseconds / 1000) });
  const texts = Object.freeze({ en: text("en"), de: text("de") });
  super(texts.en);
  this.name = "HostCommitmentTargetRefused";
  this.texts = texts;
  this.path = path;
  this.reason = reason;
  this.holders = holders;
  this.waitedMilliseconds = waitedMilliseconds;
 }
}

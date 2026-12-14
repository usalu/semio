import { createHash } from "node:crypto";
import { readdirSync } from "node:fs";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const POLICY = schema.definitions.Policy.const, TEXTS = schema.definitions.Texts.const;

/** 🗝️ The file stem a stored record of one owner carries: the first hex digits of the sha256 of the root, a dash and the first hex digits of the sha256 of the selection facts (the selected targets, sorted, and the selected inputs, sorted). The stem names the owner and what the selection asks of it and nothing of the process, session, machine or generation that wrote it, so two selections that ask different things of one owner keep two records and alternating between them infers nothing again. */
export function ownerRecordKeyV1(root, { selectedTargets, selectedInputs } = {}) {
  const facts = JSON.stringify([selectedTargets === undefined || selectedTargets === null ? null : [...new Set(selectedTargets)].sort(), [...new Set(selectedInputs ?? [])].sort()]);
  return ownerRecordOwnerKeyV1(root) + "-" + createHash("sha256").update(facts).digest("hex").slice(0, POLICY.selectionHexDigits);
}

/** 🧭️ The part of a stem that names the owner alone, shared by the records of all its selections. */
export function ownerRecordOwnerKeyV1(root) { return createHash("sha256").update(root).digest("hex").slice(0, POLICY.keyHexDigits); }

/** 📋️ Which of the owner roots already have a stored record of their selection in `directory`, from one listing: the roots with a record, and how many roots were asked. `selectionOf` names the selection facts of one root (none when absent). A directory that cannot be listed holds no record. */
export function ownerRecordsPresentV1(directory, roots, selectionOf = () => ({})) {
  let names;
  try { names = new Set(readdirSync(directory)); } catch { names = new Set(); }
  const present = new Set(roots.filter(root => names.has(ownerRecordKeyV1(root, selectionOf(root)) + POLICY.recordSuffix)));
  return Object.freeze({ present, total: roots.length });
}

/** 💬️ The one line that tells a reader how many owner records are present, in the given language (English or German); a language without text is refused, none is assumed. */
export function ownerRecordsPresentTextV1(language, census) {
  const row = TEXTS[language];
  if (row === undefined) throw new RangeError("Unsupported language: " + String(language));
  return row.present.replace("{present}", String(census.present.size)).replace("{total}", String(census.total)).replace("{missing}", String(census.total - census.present.size));
}

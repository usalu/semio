/** 🗝️ The file stem a stored record of one owner and one selection carries. */
export function ownerRecordKeyV1(root: string, selection?: Readonly<{ selectedTargets?: readonly string[] | null; selectedInputs?: readonly string[] }>): string;
/** 🧭️ The part of a stem that names the owner alone. */
export function ownerRecordOwnerKeyV1(root: string): string;
/** 📋️ Which of the owner roots already have a stored record in a directory, from one listing. */
export function ownerRecordsPresentV1(directory: string, roots: readonly string[], selectionOf?: (root: string) => Readonly<{ selectedTargets?: readonly string[] | null; selectedInputs?: readonly string[] }>): Readonly<{ present: ReadonlySet<string>; total: number }>;
/** 💬️ The one line that tells how many owner records are present. */
export function ownerRecordsPresentTextV1(language: string, census: Readonly<{ present: ReadonlySet<string>; total: number }>): string;

/** 🧭️ Selects a verified official host when its explicit URL is configured. */
export function officialHost(env: Readonly<Record<string, string | undefined>>): { url: string; proof: string; instance: string; jobs: 1 } | undefined;

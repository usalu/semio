
/** 🚫️ The unpublished or person-only command a runner's words would start through `repo`, none when they start no such command. */
export function refusedInsideRunner(words: readonly string[], root: string): string | null {
  const base = root.replaceAll("\\", "/").replace(/\/+$/u, "");
  const starts = (word: string): boolean => {
    const path = word.replaceAll("\\", "/");
    const local = base && path.startsWith(`${base}/`) ? path.slice(base.length + 1) : path;
    return ["repo", "repo.exe"].includes(path.split("/").at(-1)!) || local.replace(/^(\.\/)+/u, "") === "📜️script.ts";
  };
  const tokens = words.flatMap(word => word.split(/[\s;&|()]+/u)).map(token => token.replace(/^["']+|["']+$/gu, "")).filter(Boolean);
  const declared = commands();
  for (const [at, token] of tokens.entries()) {
    if (!starts(token)) continue;
    const path: string[] = [], passed: string[] = [];
    let first = at + 1;
    while (first < tokens.length && starts(tokens[first]!)) first++;
    for (let index = first; index < tokens.length; index++) {
      const item = tokens[index]!;
      if (["--repo", "--language", "--format"].includes(item)) index++;
      else if (item.startsWith("--")) passed.push(item.slice(2).split("=")[0]!);
      else path.push(item);
    }
    for (let length = Math.min(path.length, 3); length > 0; length--) {
      const row = declared.find(command => command.name === path.slice(0, length).join(" "));
      if (!row) continue;
      const chosen = row.flags.filter((flag: any) => passed.includes(flag.name));
      const effects = [...row.effects.filter((effect: string) => !chosen.some((flag: any) => flag.removes?.includes(effect))), ...chosen.flatMap((flag: any) => flag.effects ?? [])];
      if (row.mcp?.excluded || effects.includes("person")) return row.name;
      break;
    }
  }
  return null;
}

import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };

type Receipt = Readonly<{ id: string; command: string; state: string; exitCode?: number }>;
const receiptCommandLimit = 200;
const owners = new Set(roster.owners.map(owner => owner.id));
const commandPrefix = /^repo run workspace:components (?:--output=stream |--configuration=prototype )+-- describe /u;
const commandOptions = " --profile prototype --snapshot-sources";

function exactOwnerSelection(command: string): boolean {
  if (!commandPrefix.test(command) || !command.endsWith(commandOptions)) return false;
  const ids = command.replace(commandPrefix, "").slice(0, -commandOptions.length).split(" ");
  return ids.length === owners.size && new Set(ids).size === owners.size && ids.every(id => owners.has(id));
}

/** 🪪️ Checks the complete descriptor command or the repository receipt’s truncated prefix. */
export function matchesStdioDescriptorReceiptV1(command: string): boolean {
  if (exactOwnerSelection(command)) return true;
  if (command.length !== receiptCommandLimit || !commandPrefix.test(command)) return false;
  const selected = command.replace(commandPrefix, "").split(" ");
  const partial = selected.pop()!;
  const complete = new Set(selected);
  return complete.size === selected.length && selected.every(id => owners.has(id))
    && [...owners].some(id => !complete.has(id) && id.startsWith(partial));
}

/** 🔭️ Accepts only the final successful managed receipt of a settled descriptor publisher. */
export async function awaitDescriptorReleaseReceiptV1(contents: string, alive: boolean, readReceipt: (id: string) => Promise<Receipt | null>) {
  if (alive) return { state: "waiting" } as const;
  const command = contents.match(/^\[components\] running (repo run workspace:components .+) \(Ctrl\+C\)\r?$/mu)?.[1];
  if (command && exactOwnerSelection(command)) {
    const ids = [...new Set([...contents.matchAll(/^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+):/gmu)].map(match => match[1]!))];
    const receipts = await Promise.all(ids.map(readReceipt));
    const receipt = receipts.findLast((candidate, index) =>
      candidate !== null && candidate.id === ids[index] && (candidate.command === command || candidate.command === command.slice(0, receiptCommandLimit)));
    if (receipt?.state === "finished" && receipt.exitCode === 0) return { state: "completed", run: receipt.id } as const;
  }
  return { state: "stopped" } as const;
}

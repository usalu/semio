import { existsSync, mkdirSync, realpathSync } from "node:fs";
import { basename, join, resolve, sep } from "node:path";
import { registerTicketWriterV1 } from "./m169.ts";

export interface TicketOutputOperations {
  realpath(path: string): string;
  exists(path: string): boolean;
  makeDirectory(path: string): void;
  register(ticketDirectory: string): void;
}

const registrations = new Map<string, () => void>();

/** ✍️ Declares this process a live writer of the ticket (pid and start time) for as long as it runs, once per ticket: the driver is registered before it writes anything and released when the process exits, and a record of a process that died is reclaimed by the next reader, so no collector clears the folders of a ticket a driver works in. */
export function registerTicketOutputWriter(root: string, ticketDirectory: string, args: readonly string[] = process.argv.slice(2)): void {
  if (registrations.has(ticketDirectory)) return;
  const purpose = [basename(process.argv[1] ?? "driver"), ...args.filter((arg) => !arg.startsWith("--ticket")).slice(0, 3)].join(" ");
  const writer = registerTicketWriterV1(root, ticketDirectory, purpose);
  registrations.set(ticketDirectory, writer.release);
  process.once("exit", writer.release);
}

/** 🧹️ Releases every ticket registration of this process at once (a driver that finishes before the process ends). */
export function releaseTicketOutputWriters(): void {
  for (const release of registrations.values()) release();
  registrations.clear();
}

/** 🎫️ Keeps every diagnostic artifact within an explicitly selected repository ticket. */
export function ticketOutput(
  root: string,
  args: string[],
  environment: Readonly<Record<string, string | undefined>> = process.env,
  operations: TicketOutputOperations = {
    realpath: realpathSync,
    exists: existsSync,
    makeDirectory: (path) => mkdirSync(path, { recursive: true }),
    register: (ticketDirectory) => registerTicketOutputWriter(realpathSync(root), ticketDirectory, args),
  },
): string {
  const index = args.indexOf("--ticket");
  const ticket = args.find((arg) => arg.startsWith("--ticket="))?.slice(9) ?? (index >= 0 ? args[index + 1] : environment.SEMIO_TICKET_DIR);
  if (!ticket) throw new Error("Select the active ticket with --ticket <directory> or SEMIO_TICKET_DIR");
  const directory = operations.realpath(resolve(root, ticket));
  const tickets = operations.realpath(join(root, ".🧬semio/🦑️repo/🎫️tickets"));
  if (!directory.startsWith(`${tickets}${sep}`) || !operations.exists(join(directory, "🎫️ticket.json"))) throw new Error("Diagnostic output requires an existing repository ticket");
  operations.register(directory);
  const generated = join(directory, "🗑️generated");
  operations.makeDirectory(generated);
  if (operations.realpath(generated) !== generated) throw new Error("Diagnostic output requires a physical generated directory within the ticket");
  const output = join(generated, "nx");
  operations.makeDirectory(output);
  if (operations.realpath(output) !== output) throw new Error("Diagnostic output requires a physical output directory within the ticket");
  return output;
}

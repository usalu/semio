/** ✍️ The script side of the two-writer law: `count` archive appends through the dev server's `appendArchive`, one document each. Usage: bun writer.ts <log> <count>. */
import { appendArchive } from "../../../../../🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts";

const [path, count] = process.argv.slice(2);
process.stdout.write("ready\n");
for (let index = 0; index < Number(count); index += 1) appendArchive(path!, `script-${index}`, "law.schema", new Uint8Array(64).fill(index % 251));

const mebibytes = Number(process.argv[2] ?? 1);
const line = "burst output line of a task that prints megabytes without waiting for anyone\r\n";
const chunk = line.repeat(1024);
let written = 0;
const total = mebibytes * 1024 * 1024;
const pump = () => {
  while (written < total) {
    written += chunk.length;
    if (!process.stdout.write(chunk)) return void process.stdout.once("drain", pump);
  }
  process.stdout.write("burst-done\r\n");
};
pump();

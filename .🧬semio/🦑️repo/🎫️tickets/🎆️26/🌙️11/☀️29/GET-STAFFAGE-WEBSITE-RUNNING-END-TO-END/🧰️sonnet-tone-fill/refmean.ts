import { python } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️.ts";
const d = process.env.DUMP!;
console.log(python(`${import.meta.dir}/refmean.py`, "documents", [...["reference-20-0","ours-0","reference-20-45","ours-45"].map((n) => `${d}/${n}.pdf`)]));

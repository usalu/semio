/** [DEBUG] Runs patterngeometry.py (pikepdf) on the aligned screen PDF. */
import { python } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️.ts";
console.log(python(`${import.meta.dir}/patterngeometry.py`, "documents", [`${process.env.DUMP}/a-screen.pdf`]));

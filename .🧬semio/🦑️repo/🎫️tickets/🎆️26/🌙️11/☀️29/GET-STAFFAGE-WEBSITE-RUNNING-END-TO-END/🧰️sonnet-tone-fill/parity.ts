/** [DEBUG] Runs parity.py the way the tests run their oracles (uv, locked group geometry); needs $OUT, the projections written by projections.ts. */
import { python } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️.ts";
console.log(python(`${import.meta.dir}/parity.py`, "geometry", []));

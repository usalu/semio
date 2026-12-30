import { link, mkdtemp, open, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import schema from "./cad-qualification.schema.json" with {type: "json"};

const fields = schema.properties;
export const productionGates = Object.freeze([...fields.gates.const]);

/** 🧾 Records an exact complete production run after packed file verification. */
export function createQualificationReceipt(pins, results, production, postVerified) {
  if (!production || !postVerified || results.length !== productionGates.length ||
      results.some(({name, exit}, index) => name !== productionGates[index] || exit !== 0)) {
    throw Error("A complete, passing CAD production run is required");
  }
  const receipt = {...pins, version: fields.version.const, host: fields.host.const, gates: productionGates};
  if (Object.keys(receipt).length !== schema.required.length ||
      schema.required.some(key => !Object.hasOwn(receipt, key)) ||
      Object.entries(fields).some(([key, rule]) => rule.pattern !== undefined &&
        (typeof receipt[key] !== "string" || !new RegExp(rule.pattern + "(?![\\s\\S])", "u").test(receipt[key])))) {
    throw Error("Invalid CAD qualification identity");
  }
  return receipt;
}

/** 🔏 Publishes a complete receipt once without replacing an earlier result. */
export async function publishQualificationReceipt(path, receipt) {
  const scratch = await mkdtemp(join(dirname(path), ".q-"));
  const file = join(scratch, "q");
  try {
    const handle = await open(file, "wx", 0o600);
    try {
      await handle.writeFile(JSON.stringify(receipt) + "\n");
      await handle.sync();
    } finally {
      await handle.close();
    }
    await link(file, path);
  } finally {
    await rm(scratch, {recursive: true, force: true});
  }
}

/** 🗂️ The CAD vitest base configuration over the files named in SEMIO_CAD_FILES (one path per line, relative to the repository root). */
import { resolve } from "node:path";
import shim from "./cad-vitest-missing-files.config.ts";

const files = process.env.SEMIO_CAD_FILES!.split("\n").filter(Boolean).map((file) => resolve(process.cwd(), file));

export default { ...shim, test: { ...shim.test, include: files, includeSource: [] } };

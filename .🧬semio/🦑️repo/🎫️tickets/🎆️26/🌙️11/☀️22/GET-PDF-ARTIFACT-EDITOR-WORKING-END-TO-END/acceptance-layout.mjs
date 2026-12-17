import {basename, isAbsolute, join, resolve} from "node:path";

/** 🧭️ Names the ordinary ticket's input and generated-output roots. */
export function acceptanceLayoutV1(ticket) {
 if (!isAbsolute(ticket) || resolve(ticket) !== ticket) throw new Error("Canonical ticket directory required");
 return Object.freeze({input: ticket, output: join(ticket, "🗑️generated")});
}

/** 🗂️ Names a single suite output inside an already selected output owner. */
export function acceptanceSuiteOutputV1(output, run, suite) {
 if (!isAbsolute(output) || resolve(output) !== output || [run, suite].some(value => !value || value === "." || value === ".." || basename(value) !== value || value.includes("\\") || value.includes("/"))) throw new Error("Canonical output and single path segments required");
 return join(output, run, suite);
}

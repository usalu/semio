export const pdfCustodyNames = ["stdio_pdf", "stdio_pdf_1_4", "stdio_pdf_1_7_editors", "stdio_pdf_1_7_viewers", "space", "stdio"].map(name => `semio_hub_${name}_component.wasm`);
type Entry = { name: string; sha256: string };
type Receipt = { version: 1; state: "complete"; cargoFinished: "prototype"; directory: string; observationSha256: string; files: Entry[] };

/** 🎛️ Selects the provider capture roster without changing its authority-only route. */
export function providerCaptureSelection(args: readonly string[]) {
 if (args.length > 1 || (args[0] !== undefined && args[0] !== "check-authority" && args[0] !== "--prerequisites")) throw Error("Expected no argument, check-authority or --prerequisites");
 const prerequisites = args[0] === "--prerequisites";
 const names = prerequisites ? ["space", "stdio"] : ["stdio-pdf", "stdio-pdf-1-4", "stdio-pdf-1-7-editors", "stdio-pdf-1-7-viewers", "space", "stdio"];
 return { checkAuthority: args[0] === "check-authority", prerequisites, packages: names.map(name => `semio-hub-${name}-component`) };
}

/** 🧾️ Describes the completed retained compiler capture for the descriptor consumer. */
export function retainedPdfCustody(directory: string, observationSha256: string, files: Entry[]): Receipt {
 return { version: 1, state: "complete", cargoFinished: "prototype", directory, observationSha256, files };
}

/** 🔍️ Checks the exact observed PDF component roster and any compiler observation digest. */
export function validatePdfCustody(value: unknown): Entry[] {
 const row = value as { version?: unknown; state?: unknown; cargoFinished?: unknown; observationSha256?: unknown; files?: Entry[] } | null;
 if (row?.version !== 1 || row.state !== "complete" || row.cargoFinished !== "prototype") throw Error("Complete prototype PDF custody required");
 const digest = row.observationSha256;
 if (digest !== undefined && (typeof digest !== "string" || !/^[a-f0-9]{64}$/u.test(digest))) throw Error("Invalid compiler observation digest");
 const files = row.files;
 if (!Array.isArray(files) || ![4, 6].includes(files.length)) throw Error("Exact PDF component roster required");
 const names = pdfCustodyNames.slice(0, files.length);
 const actual = new Set(files.map(file => file?.name));
 const complete = actual.size === names.length && names.every(name => actual.has(name));
 const validHashes = files.every(file => typeof file?.sha256 === "string" && /^[a-f0-9]{64}$/u.test(file.sha256));
 if (!complete || !validHashes) throw Error("Exact PDF component roster required");
 return files;
}

/** 🔐️ Checks the independent Space and Stdio activation prerequisite roster. */
export function validatePrerequisiteCustody(value: unknown): Entry[] {
 const row = value as { version?: unknown; state?: unknown; cargoFinished?: unknown; observationSha256?: unknown; files?: Entry[] } | null;
 if (row?.version !== 1 || row.state !== "complete" || row.cargoFinished !== "prototype" || typeof row.observationSha256 !== "string" || !/^[a-f0-9]{64}$/u.test(row.observationSha256)) throw Error("Complete prototype prerequisite custody required");
 const files = row.files, names = pdfCustodyNames.slice(4);
 if (!Array.isArray(files) || files.length !== names.length || new Set(files.map(file => file?.name)).size !== names.length || !names.every(name => files.some(file => file?.name === name)) || !files.every(file => typeof file?.sha256 === "string" && /^[a-f0-9]{64}$/u.test(file.sha256))) throw Error("Exact prerequisite component roster required");
 return files;
}

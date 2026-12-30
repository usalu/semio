/** 🧪️ Runs Architect proof against the supervised single-app playground and its owned filesystem data. */
process.env.SEMIO_PROGRAMMING_GATE = "local-folder-proof";
await import("./verify-pages.ts");

export {};

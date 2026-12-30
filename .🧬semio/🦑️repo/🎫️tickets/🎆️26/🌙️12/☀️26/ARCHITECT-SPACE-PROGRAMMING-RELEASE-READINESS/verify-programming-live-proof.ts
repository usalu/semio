/** 🧪️ Runs the core interactive proof against an explicitly local repo-supervised Play server. */
process.env.SEMIO_PROGRAMMING_GATE = "live-proof";
await import("./verify-pages.ts");

export {};

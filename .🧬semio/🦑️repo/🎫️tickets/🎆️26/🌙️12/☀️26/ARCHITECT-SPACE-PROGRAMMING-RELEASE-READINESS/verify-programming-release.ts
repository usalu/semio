/** 🧪️ Runs the normal workbench and saved large-result gates against one staged Pages release. */
process.env.SEMIO_PROGRAMMING_GATE = "production";
await import("./verify-pages.ts");
await import("./verify-large-checks.ts");

export {};

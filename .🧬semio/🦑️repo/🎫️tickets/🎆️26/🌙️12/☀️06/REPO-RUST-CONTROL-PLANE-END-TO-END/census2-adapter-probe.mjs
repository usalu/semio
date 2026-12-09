const L = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const { runNestedCargoPackageAdapter } = await import(L + "📽️projection/🧩️package-adapter/📦️publication/🟦️.ts");
runNestedCargoPackageAdapter(process.argv[2], process.argv[3] ?? "preview");

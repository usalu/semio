/** 📦️ Assembles, audits and seals a site from an already captured lean component. */
const { spawnSync } = require("node:child_process");
const { join } = require("node:path");
const result = spawnSync(process.execPath, [join(__dirname, "assemble-current-release.cjs"), process.argv[2], String(process.pid), process.argv[3]], { stdio: "inherit",
  env: { ...process.env, PDF_COMPONENT_FINAL_LTO: "off", PDF_SNAPSHOT_CODEGEN_UNITS: "32", PDF_COMPONENT_CODEGEN_UNITS: "32", PDF_COMPONENT_LINK_MAP: "0" } });
process.exit(result.status ?? 1);

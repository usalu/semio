import {
  trustedBootstrapPreflightComponentsV1,
  trustedBootstrapPreflightDescriptorsV1,
  trustedBootstrapPreflightSelectionV1,
  trustedBootstrapSelectPackages,
} from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";

/** 🔏️ Audits each canonical PDF catalog prerequisite with the actual repository inputs. */
const selected = trustedBootstrapSelectPackages("stdio,stdio-pdf,gis,space");
const root = process.cwd();
for (const [name, check] of Object.entries({
  selection: trustedBootstrapPreflightSelectionV1,
  descriptors: trustedBootstrapPreflightDescriptorsV1,
  components: trustedBootstrapPreflightComponentsV1,
})) {
  try {
    check(root, selected);
    console.log(name + " accepted");
  } catch (error) {
    console.error(name + " refused");
    console.error(error instanceof Error ? error.message : error);
    process.exitCode = 1;
  }
}

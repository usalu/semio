import { join } from "node:path";
import { receiveScriptProcessInvocation } from "@semio-tech/process/routing";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { LocalHubHostLedgerV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🎛️host/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { validateAndPublishTrustedStdioGisCandidate } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { COLLAB_E2E_USER1_EMAIL, COLLAB_E2E_USER1_PASSWORD, COLLAB_E2E_USER2_EMAIL, COLLAB_E2E_USER2_PASSWORD } from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts";
import { collabScopesV1 } from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🧭️scope-and-dev-servers/🟦️.ts";
import { collabProvisionCredentials, collabScanPort, collabStartHub } from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🏠️hub-start-and-credentials/🟦️.ts";
import { runNormBrowserAcceptanceV1 } from "../../../../../../../✏️s/🔌️plugins/📕️norm/🧪️tests/🌐️browser/🟦️.ts";

await receiveScriptProcessInvocation(process.env, async invocation => {
  const control = scriptCompilerAdmissionControlV1(invocation, "norm:two-human", 0);
  const selection = trustedBootstrapSelectPackages("stdio,gis,space,norm,norm-eurocode-structural");
  await withBuiltLocalHubHostV1(invocation, control, (host, ctx) =>
    withMaterializedTrustedCatalogBundleV1(host, ctx.control, selection, async (receipt, phase) => {
      await validateAndPublishTrustedStdioGisCandidate(host, phase, receipt);
      await withLocalHubHostTaskV1(host, phase, context => {
        const scope = { host, context, servers: new Set<never>(), ledger: new LocalHubHostLedgerV1(), live: true, serverBirths: 0 };
        return collabScopesV1.run(scope, async () => {
          const used = new Set<number>();
          const port = collabScanPort("NORM_JOURNEY_HUB_PORT", used);
          const serve = collabScanPort("NORM_JOURNEY_SHELL_PORT", used);
          await collabProvisionCredentials();
          Object.assign(process.env, {
            SEMIO_TWO_HUMAN_USER1_EMAIL: COLLAB_E2E_USER1_EMAIL,
            SEMIO_TWO_HUMAN_USER1_PASSWORD: COLLAB_E2E_USER1_PASSWORD,
            SEMIO_TWO_HUMAN_USER2_EMAIL: COLLAB_E2E_USER2_EMAIL,
            SEMIO_TWO_HUMAN_USER2_PASSWORD: COLLAB_E2E_USER2_PASSWORD,
          });
          const running = await collabStartHub(host, port, "boot");
          try {
            await runNormBrowserAcceptanceV1(invocation, context.workspace, [
              "--hub", `http://127.0.0.1:${port}`, "--serve", `http://127.0.0.1:${serve}/`, "--locale", "en",
              "--kinds", "s.norm-eurocode-structural.en1993", "--out", join(import.meta.dir, "🗑️generated", "two-human"),
            ]);
          } finally {
            await running.kill();
            scope.live = false;
            scope.ledger.stop();
          }
        });
      });
    }));
});

# Optional attachment and page-organization gates

The ticket static runner accepts `--gates attachments,page-organization`, scheduling four independent jobs: `attachments-en`, `attachments-de`, `page-organization-en`, `page-organization-de`. Each job uses its own browser and output directory and invokes the mounted-control journey and independent MuPDF/pypdf checks described in `ATTACHMENT-PANEL-SMOKE-DRAFT.md` and `PAGE-ORGANIZATION-SMOKE-DRAFT.md`. The runner rejects successful child exits unless the locale-specific journey and console evidence contain every expected phase and oracle outcome. Ambient PDF overrides are stripped as in the other static jobs.

The existing seven-group watcher and default groups remain unchanged. The new selector/interaction paths remain unverified in a live browser, so these are optional draft gates, not claimed passes. Plan/evidence tests passed 24 cases, including missing stages, wrong locale and invalid oracle output; a no-browser dry run produced exactly the four jobs. The fixture and syntax checks are recorded in the two draft documents. No browser or Cargo run was started.

After the intended candidate is independently sealed and capacity permits, the concrete Rel16 command from the repo root is:

`repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/run-static-acceptance.ts' --site '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/out13' --run optional-r16 --gates attachments,page-organization`

The runner does not itself verify the site seal. Use a fresh run name and preserve the independently verified seal beside the resulting evidence.

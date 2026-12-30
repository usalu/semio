# Credential exposure location

The environment-inspection command ran as `20261228T180034117Z-6363-gisu7c`. Its public tool result exposed a configured remote-cache credential. The credential key is also present in the service-managed `output.log` and `run.json` under `.cache/f/runs/20261228T180034117Z-6363-gisu7c/`. The command had no ticket-output redirection. The four reports authored in this lane were checked for the credential key and did not contain it.

This follow-up did not read or repeat the credential value, inspect any further environment, alter shared configuration, remove service-managed logs, or perform external rotation.

The two exact completed local records now carry a redacted value, verified without printing it. The original tool result was already emitted. The cache service credential still requires rotation by an authorized owner. Shared environment and service configuration were not changed. Redaction run `20261228T180316965Z-13358-ciasgt`.

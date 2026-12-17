# Host Capacity Policy Alignment

The host capacity schema and decision implementation no longer include the disk-image `attaches` admission rule. The authored repository policy still included `hostCapacity.attaches`, so the closed schema refused it. Removed that obsolete property without weakening schema validation.

The live authored policy passed both `readHostCapacityPolicyV1` and independent Ajv validation. Both rejected a policy with `attaches` reintroduced. The existing followup test could not load due to the unrelated missing `repositoryPartitionReclaimRuleV1` export in the cache budget module.

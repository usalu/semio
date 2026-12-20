# Host Capacity Policy Recovery

The authored policy added `quietMinimumMegabytes: 640` without a schema definition or implementation in the current capacity owner. The decision code and closed schema matched the previously accepted 8d3 source; the field was the only semantic hostCapacity difference. Removed that unconsumed field, leaving the schema, all existing floors and admission logic unchanged.

The corrected hostCapacity value matches the accepted 8d3 value, and independent AJV validation against the closed Policy schema passes. `repo capacity status --json --summary` returned exit 0. A focused follow-up suite could not start because of a separate missing `leaseTimeoutHolderOfV1` export, which is being handled separately. Two fleet reads failed without data.

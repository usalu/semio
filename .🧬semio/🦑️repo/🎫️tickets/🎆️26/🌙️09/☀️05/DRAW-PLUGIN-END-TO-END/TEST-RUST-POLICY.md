# Test Rust Policy Schema

The current policy includes `texts.retainedRefused`, while its closed schema omitted the property. Both the repository validator and AJV reproduced the rejection. The schema now requires that text under the existing bilingual Text definition, retaining the closed object constraint.

The focused policy schema test passed four assertions with both validators, including rejection when the required text is missing.

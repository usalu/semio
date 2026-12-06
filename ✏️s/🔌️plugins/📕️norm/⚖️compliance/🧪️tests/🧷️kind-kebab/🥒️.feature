@capability-norm-kind-kebab
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Mutation kinds equal the kebab case of their variant
  The `dsl::Mutations` derive computes every kind as the kebab case of the variant and fails to compile otherwise. The Python adapter `🐍️.py` re-derives the kebab case independently and reads the leaf sources as text.

  @id-kind-kebab-of-variants
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Kinds follow the derive
    Given a mutation leaf with variant ChangeActionVK
    When its kind is compared with the kebab case of the variant
    Then the kind is change-action-vk

  @id-kind-kebab-keeps-digits
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Digits do not split
    Given a mutation leaf with variant ChangeFloorPsi2
    Then its kind is change-floor-psi2

  @id-kind-kebab-of-every-leaf
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The whole repository follows the derive
    Given all norm artifacts
    Then no mutation leaf has a kind that differs from its derived kebab case

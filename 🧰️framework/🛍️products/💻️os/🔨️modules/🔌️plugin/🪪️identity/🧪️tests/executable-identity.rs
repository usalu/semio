//! 🧪 Explicitly named executable identities are deterministic and distinct per schema id.
use super::*;

#[test]
fn named_identity_is_deterministic_and_distinct() {
    let first = ArtifactExecutableIdentity::named("s.stdio.idml.mutation.replace-part.v1");
    assert_eq!(first, ArtifactExecutableIdentity::named("s.stdio.idml.mutation.replace-part.v1"));
    assert_ne!(first, ArtifactExecutableIdentity::named("s.stdio.idml.mutation.replace-package.v1"));
    assert_ne!(ArtifactExecutableIdentity::named(""), ArtifactExecutableIdentity::named("a"));
}

# Consent door dependency

The durable installer log reports E0432 in the consent-door crate: its source imports three symbols from semio_framework_hash but its Cargo manifest had no production dependency on that internal package. The g1-m10 peer carried the same missing manifest edge. The manifest now declares the existing workspace package.

Python tomllib confirmed the workspace dependency resolves to the internal semio-framework-hash crate; its existing Cargo.lock row lacks the new edge and therefore requires the normal detached lock settlement before capture. The installer was not rerun. Earlier xcrun temporary-cache messages in the same log were warnings, not the fatal compiler diagnostic.

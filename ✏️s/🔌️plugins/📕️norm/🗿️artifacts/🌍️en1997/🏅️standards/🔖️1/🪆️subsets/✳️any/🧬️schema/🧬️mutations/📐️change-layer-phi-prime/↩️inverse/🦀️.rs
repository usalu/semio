use crate::change_layer_phi_prime::ChangeLayerPhiPrime;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangeLayerPhiPrime, base: &En1997Snapshot) -> Option<crate::change_layer_phi_prime::ChangeLayerPhiPrime> {
    (|| {
    let v = base.layers.iter().find(|f| f.id == payload.id).map(|f| f.phi_prime_deg).unwrap_or(payload.new_phi_prime_deg);
    Some(ChangeLayerPhiPrime { id: payload.id.clone(), new_phi_prime_deg: v })

    })()
}

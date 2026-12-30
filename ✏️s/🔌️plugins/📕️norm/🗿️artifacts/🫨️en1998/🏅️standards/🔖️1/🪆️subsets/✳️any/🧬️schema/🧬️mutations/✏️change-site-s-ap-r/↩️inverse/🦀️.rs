//! ↩️ Inverse for `change-site-s-ap-r`: undo applies the last step first, so the value comes last and its statement survives the change of the value.
use crate::change_site_s_ap_r::ChangeSiteSApR;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeSiteSApR, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_site_s_ap_r::ChangeSiteSApR> + From<crate::change_stated_zero::ChangeStatedZero> {
    let restored = std::iter::once(Op::from(ChangeSiteSApR { new_s_ap_r: base.site.s_ap_r }));
    Ok(crate::change_stated_zero::restating(crate::change_site_s_ap_r::diff::diff(payload, base).diff(), base).chain(restored).collect())
}

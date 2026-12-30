//! ↩️ Inverse for `change-site-a-gr`: undo applies the last step first, so the value comes last and its statement survives the change of the value.
use crate::change_site_a_gr::ChangeSiteAGr;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeSiteAGr, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_site_a_gr::ChangeSiteAGr> + From<crate::change_stated_zero::ChangeStatedZero> {
    let restored = std::iter::once(Op::from(ChangeSiteAGr { new_a_gr: base.site.a_gr }));
    Ok(crate::change_stated_zero::restating(crate::change_site_a_gr::diff::diff(payload, base).diff(), base).chain(restored).collect())
}

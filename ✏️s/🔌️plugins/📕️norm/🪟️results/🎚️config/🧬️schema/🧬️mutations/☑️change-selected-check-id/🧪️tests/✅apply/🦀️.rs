use crate::mutations::change_selected_check_id::ChangeSelectedCheckId;
use crate::schema::NormResultsWindowConfig;
use crate::mutations::NormResultsWindowConfigMutation;

#[semio_framework_async_macros::async_test]
async fn selecting_and_clearing_a_check_obeys_the_inverse_sum_law() {
    let id = |value: &str| Some(value.to_owned());
    for (before, id) in [(id("en1992.a"), id("en1992.b")), (id("en1992.a"), None), (None, id("en1992.a")), (id("en1992.c"), id("en1992.c"))] {
        let base = NormResultsWindowConfig { selected_check_id: before };
        let mutation: NormResultsWindowConfigMutation = ChangeSelectedCheckId { id }.into();
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}

//! 👥️ The member kinds a form owns: the value child of its structure and the table child of its results.

semio_os_kernel::space_member_groups! {
    pub enum FormsMembers, FormsMembersOpen {
        Table(semio_s_artifact_stdio_semio_table_member::SemioTableMember),
        Value(semio_s_artifact_stdio_semio_value_member::SemioValueMember),
    }
}

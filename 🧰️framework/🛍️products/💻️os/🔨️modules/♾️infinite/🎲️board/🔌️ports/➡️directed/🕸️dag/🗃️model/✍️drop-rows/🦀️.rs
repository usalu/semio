//! ✍️ The edit rows a canvas only sends when its scene opts in: what a dropped palette item or wire and a delete key add. See [`super`].

/// 🪢️ The node an app wants created where a new wire is released on nothing, and the port of it each drag direction lands on.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DagWireInsert {
    pub neuron_kind: String,
    pub input_port: Option<String>,
    pub output_port: Option<String>,
}

/// ✅️ The rows one scene accepts beyond the ones every graph does; all off unless declared.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DagDropRows {
    pub insert: bool,
    pub insert_wired: Option<DagWireInsert>,
    pub delete: bool,
}

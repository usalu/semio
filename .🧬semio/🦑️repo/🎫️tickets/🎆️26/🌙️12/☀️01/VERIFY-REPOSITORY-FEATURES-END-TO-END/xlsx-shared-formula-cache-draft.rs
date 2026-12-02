// Imports to add in materialized_dependents: extract_cell_value, shared_formula_masters, SharedFormulas.
// Local beside dependents: let mut group_cache: Option<(usize, SharedFormulas)> = None;
// Replace the per-follower cell_value_of call with the following expression.
let old_value = {
    let cell_type = attribute_value(cell.node, &cell.scope, &[""], "t")?;
    let shared = group_cache.as_ref().map(|(count, _)| *count).unwrap_or_else(|| shared_strings(snapshot).map_or(0, |table| table.positions.len()));
    let index = shared_formula_index(children, &cell.scope, &cell.namespace)?;
    let empty = SharedFormulas::new();
    let (masters, position) = if index.is_some() {
        if group_cache.is_none() { group_cache = Some((shared, shared_formula_masters(&refs)?)); }
        (&group_cache.as_ref().expect("cached shared masters").1, Some((cell.row, cell.col)))
    } else { (&empty, None) };
    extract_cell_value(children, &cell.scope, &cell.namespace, cell_type, shared, part_path, masters, position).map_err(|error| error.to_string())?
};

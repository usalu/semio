//! 🔎️ Borrowed reads of an operator's original input dictionary.

use neural_engine::{Atom, Dictionary, Value};
use semio_framework_3d_brep_engine::Brep;
use semio_framework_value::{ValueError, ValueRefusalKind};

/// 🔑️ The canonical geometry handle of one input port.
pub fn geometry_handle<'a>(input: &'a Dictionary, channel: &str) -> Result<&'a str, ValueError> {
    geometry_atom_handle(input.get(channel))
}

/// 📄️ The text document of an import request.
pub fn exchange_text(input: &Dictionary) -> Result<&str, ValueError> {
    input.get("data").and_then(Value::as_dictionary).and_then(|value| value.get("value"))
        .and_then(Value::as_atom).and_then(Atom::as_str)
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "original exchange import requires a text data value"))
}

/// 🪪️ The canonical handle of one geometry value.
pub fn geometry_atom_handle(value: Option<&Value>) -> Result<&str, ValueError> {
    geometry_handle_value(value).filter(|source| source.len() == 64)
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "geometry operation requires a canonical handle"))
}

/// 🔎️ The handle text of one geometry value, if it has one.
pub fn geometry_handle_value(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_dictionary).and_then(|value| value.get("handle")).and_then(Value::as_atom).and_then(Atom::as_str)
}

/// 🪆️ The two Loft profiles in list order.
pub fn loft_profiles(input: &Dictionary) -> Result<[&str; 2], ValueError> {
    let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "original Loft requires two profiles in a geometry list");
    let list = input.get("profiles").and_then(Value::as_dictionary)
        .filter(|list| list.schema() == Some("list") && list.len() == 3).ok_or_else(invalid)?;
    let read = |rank: usize| {
        let (key, value) = list.entry_at_rank(rank + 1).ok_or_else(invalid)?;
        let index = key.parse::<usize>().map_err(|_| invalid())?;
        Ok::<_, ValueError>((index, geometry_atom_handle(Some(value))?))
    };
    let (first_index, first) = read(0)?;
    let (last_index, last) = read(1)?;
    if first_index == last_index { return Err(invalid()); }
    Ok(if first_index < last_index { [first, last] } else { [last, first] })
}

/// 🕳️ The optional list of faces a shell leaves open.
pub fn shell_open_faces(input: &Dictionary) -> Result<Option<&Dictionary>, ValueError> {
    input.get("openFaces").map(|value| value.as_dictionary().filter(|list| list.schema() == Some("list"))
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "shell openings require a geometry list"))).transpose()
}

/// 📏️ The traversal depth a dictionary lookup needs.
pub fn dictionary_depth(dictionary: &Dictionary) -> usize {
    dictionary.len().checked_ilog2().map_or(1, |log| 2 * (log as usize + 1))
}

/// 🔢️ One finite numeric input component.
pub fn number(input: &Dictionary, port: &str, field: &str) -> Result<f64, ValueError> {
    input.get(port).and_then(Value::as_dictionary).and_then(|value| value.get(field)).and_then(Value::as_atom)
        .and_then(Atom::as_f64).filter(|value| value.is_finite())
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "geometry input requires a finite numeric component"))
}

/// 📍️ One input point.
pub fn point(input: &Dictionary, port: &str) -> Result<[f64; 3], ValueError> {
    Ok([number(input, port, "x")?, number(input, port, "y")?, number(input, port, "z")?])
}

/// 🚫️ The refusal of a malformed point list.
pub fn invalid_point_list() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "geometry requires a dense list of finite ordered points")
}

/// 🧵️ The ordered point list of the input.
pub fn point_list(input: &Dictionary) -> Result<&Dictionary, ValueError> {
    input.get("points").and_then(Value::as_dictionary).filter(|list| list.schema() == Some("list"))
        .ok_or_else(invalid_point_list)
}

/// ⛔️ The refusal of malformed Coons boundaries.
pub fn invalid_boundary_list() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "Coons patch requires four ordered lists of boundary points")
}

/// 🪟️ The four Coons boundary lists.
pub fn nested_boundary_list(input: &Dictionary) -> Result<&Dictionary, ValueError> {
    input.get("curves").and_then(Value::as_dictionary).filter(|list| list.schema() == Some("list"))
        .ok_or_else(invalid_boundary_list)
}

/// 🧶️ One Coons boundary point list.
pub fn boundary_point_list(source: &Dictionary, index: usize) -> Result<&Dictionary, ValueError> {
    let names = ["0", "1", "2", "3"];
    source.get(names[index]).and_then(Value::as_dictionary).filter(|list| list.schema() == Some("list"))
        .ok_or_else(invalid_boundary_list)
}

/// 🗝️ The decimal dictionary key of a list index.
pub fn list_key(mut index:usize,digits:&mut [u8;20])->&str{
    let mut start=digits.len();
    loop {
        start-=1;
        digits[start]=b'0'+(index%10)as u8;
        index/=10;
        if index==0{break;}
    }
    std::str::from_utf8(&digits[start..]).expect("decimal index is ASCII")
}

/// 🔢️ A spline degree or control count as the whole number it states; fractional, negative and non-finite values are refused.
pub fn spline_number(input: &Dictionary, key: &str) -> Result<usize, ValueError> {
    let value = number(input, key, "value")?;
    if !(0.0..=65_536.0).contains(&value) || value.fract() != 0.0 {
        return Err(ValueError::literal(ValueRefusalKind::InvalidValue, if key == "degree" { "curve.spline-degree: The spline degree must be a whole number of at least 1 / Der Splinegrad muss eine ganze Zahl von mindestens 1 sein" } else { "curve.spline-controls: The control point count must exceed the degree and must not exceed the number of points / Die Anzahl der Kontrollpunkte muss größer als der Grad sein und darf die Anzahl der Punkte nicht übersteigen" }));
    }
    Ok(value as usize)
}

/// 📌️ The point at one index of a list.
pub fn listed_point(list:&Dictionary,index:usize)->Result<[f64;3],ValueError>{
    point(list,list_key(index,&mut [0;20]))
}

/// 🩹️ The shape, selected faces, count and input depth of a defeature request.
pub fn defeature_source(input: &Dictionary) -> Result<(&str, [&str; Brep::DEFEATURE_FACE_COUNT], usize, usize), ValueError> {
    let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "defeature requires the bore wall and any floor or all twenty distinct fillet faces");
    let list = input.get("faces").and_then(Value::as_dictionary)
        .filter(|list| list.schema() == Some("list")).ok_or_else(invalid)?;
    let count = list.len().saturating_sub(1);
    if !matches!(count, 1 | 2 | Brep::DEFEATURE_FACE_COUNT) { return Err(invalid()); }
    let mut depth = dictionary_depth(input).max(dictionary_depth(list));
    let shape = input.get("geometry");
    if let Some(dictionary) = shape.and_then(Value::as_dictionary) { depth = depth.max(dictionary_depth(dictionary)); }
    let mut members = [""; Brep::DEFEATURE_FACE_COUNT];
    for (index, member) in members[..count].iter_mut().enumerate() {
        let value = list.get(list_key(index, &mut [0; 20]));
        if let Some(dictionary) = value.and_then(Value::as_dictionary) { depth = depth.max(dictionary_depth(dictionary)); }
        *member = geometry_atom_handle(value).map_err(|_| invalid())?;
    }
    Ok((geometry_atom_handle(shape)?, members, count, depth))
}

/// 🙅️ The refusal of a malformed sewing request.
pub fn invalid_sew_input() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "sewing requires an ordered list of six original faces")
}

/// 🧷️ The face list of a sewing request.
pub fn sew_faces(input: &Dictionary) -> Result<&Dictionary, ValueError> {
    input.get("faces").and_then(Value::as_dictionary).filter(|list| list.schema() == Some("list")).ok_or_else(invalid_sew_input)
}

/// 🪡️ One face handle of a sewing request.
pub fn sew_face(input: &Dictionary, index: usize) -> Result<&str, ValueError> {
    geometry_handle(sew_faces(input)?, list_key(index, &mut [0; 20]))
}

/// 🧺️ The solid list of a compound request.
pub fn compound_members(input:&Dictionary)->Result<&Dictionary,ValueError>{
    input.get("solids").and_then(Value::as_dictionary).filter(|list|list.schema()==Some("list"))
        .ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"compound requires an ordered list of original solids"))
}

/// 🧱️ One solid handle of a compound request.
pub fn compound_member(input:&Dictionary,index:usize)->Result<&str,ValueError>{
    geometry_handle(compound_members(input)?,list_key(index,&mut [0;20]))
}

//! 🏷️ Resolves qualified XML names against scoped namespace declarations.

use super::XmlNode;

/// 🧭️ Extends an inherited namespace scope with declarations authored on one XML element.
pub fn namespace_scope(parent: &[(String, String)], node: &XmlNode) -> Vec<(String, String)> {
    namespace_scope_view(parent, node).into_owned()
}

/// 🌿️ Borrows inherited bindings until an element declares its own namespace.
pub fn namespace_scope_view<'a>(parent: &'a [(String, String)], node: &XmlNode) -> std::borrow::Cow<'a, [(String, String)]> {
    let mut scope = std::borrow::Cow::Borrowed(parent);
    let XmlNode::Element { attrs, .. } = node else { return scope };
    for attribute in attrs {
        let prefix = if attribute.name == "xmlns" { Some("") } else { attribute.name.strip_prefix("xmlns:") };
        if let Some(prefix) = prefix {
            let bindings = scope.to_mut();
            if let Some(binding) = bindings.iter_mut().find(|(bound, _)| bound == prefix) {
                binding.1.clone_from(&attribute.value);
            } else {
                bindings.push((prefix.into(), attribute.value.clone()));
            }
        }
    }
    scope
}

/// 🏷️ Borrows the namespace and local name of an element's qualified name.
pub fn element_name_view<'a>(name: &'a str, scope: &'a [(String, String)]) -> Result<(&'a str, &'a str), String> {
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));
    let binding = scope.iter().rev().find(|(bound, _)| bound == prefix).map(|(_, value)| value.as_str());
    let namespace = if prefix.is_empty() { binding.unwrap_or("") }
        else { binding.ok_or_else(|| format!("unbound XML namespace prefix in element {name}"))? };
    Ok((namespace, local))
}

/// 🧭️ Resolves an element qualified name; the default namespace applies to unprefixed elements.
pub fn expanded_element_name(name: &str, scope: &[(String, String)]) -> Result<(String, String), String> {
    element_name_view(name, scope).map(|(namespace, local)| (namespace.into(), local.into()))
}

fn attribute_name_view<'a>(name: &'a str, scope: &'a [(String, String)]) -> Result<(&'a str, &'a str), String> {
    let Some((prefix, local)) = name.split_once(':') else { return Ok(("", name)) };
    let namespace = match prefix {
        "xml" => "http://www.w3.org/XML/1998/namespace",
        "xmlns" => "http://www.w3.org/2000/xmlns/",
        _ => scope.iter().rev().find(|(bound, _)| bound == prefix).map(|(_, value)| value.as_str())
            .ok_or_else(|| format!("unbound XML namespace prefix in attribute {name}"))?,
    };
    Ok((namespace, local))
}

/// 🧭️ Resolves an attribute qualified name; the default namespace never applies to attributes.
pub fn expanded_attribute_name(name: &str, scope: &[(String, String)]) -> Result<(String, String), String> {
    attribute_name_view(name, scope).map(|(namespace, local)| (namespace.into(), local.into()))
}

/// 🧭️ Matches an element by exact namespace URI and local name.
pub fn element_matches(node: &XmlNode, scope: &[(String, String)], namespaces: &[&str], local: &str) -> Result<bool, String> {
    let XmlNode::Element { name, .. } = node else { return Ok(false) };
    let (namespace, name) = element_name_view(name, scope)?;
    Ok(name == local && namespaces.contains(&namespace))
}

/// 🧭️ Reads an attribute by exact namespace URI and local name.
pub fn attribute_value<'a>(node: &'a XmlNode, scope: &[(String, String)], namespaces: &[&str], local: &str) -> Result<Option<&'a str>, String> {
    let XmlNode::Element { attrs, .. } = node else { return Ok(None) };
    for attribute in attrs {
        let (namespace, name) = attribute_name_view(&attribute.name, scope)?;
        if name == local && namespaces.contains(&namespace) {
            return Ok(Some(attribute.value.as_str()));
        }
    }
    Ok(None)
}

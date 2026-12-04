//! 🛡️ Borrowed XLSX profile checks with controlled paths and diagnostic ownership.
use super::XlsxSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_diagnostic::FaultCode;
use semio_framework_diagnostic::FaultScope;
use semio_framework_diagnostic::Severity;
use semio_framework_diagnostic::TextSpan;
use semio_os_kernel::{
    sqlite_snapshot::{SqliteSnapshotControl, SqliteSnapshotPhase},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::fmt::Arguments;
use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::native_validation::{equal, path, message};
const WORKSHEET: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml";
const VML: &str = "application/vnd.openxmlformats-officedocument.vmlDrawing";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
const OFFICE_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument";
const SHEET: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet";
const SHEET_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet";
fn diagnostic(output: &mut Vec<Diagnostic>, subset: &str, suffix: &str, severity: Severity, arguments: Arguments<'_>, control: &mut NativeEncodeControl<'_>) -> Result<(), ValueError> {
    control.charge(size_of::<Diagnostic>())?;
    output.try_reserve_exact(1).map_err(|_| ValueError::new(ValueRefusalKind::AllocationFailed, "XLSX diagnostic frontier allocation"))?;
    let code = message(format_args!("stdio.xlsx.{subset}.{suffix}"), control)?;
    let message = message(arguments, control)?;
    output.push(Diagnostic { code: FaultCode::new(code), severity, span: TextSpan::at(1, 1), message, expected: None, scope: FaultScope::default() });
    Ok(())
}
fn content_type<'a>(snapshot: &'a XlsxSnapshot, target: &str, control: &mut NativeEncodeControl<'_>) -> Result<Option<&'a str>, ValueError> {
    let key = target.trim_start_matches('/');
    let mut dot = None;
    control.scoped_stage(|control| -> Result<(), ValueError> {
        control.begin_stage(key.len())?;
        for (position, byte) in key.bytes().enumerate() {
            if byte == b'.' {
                dot = Some(position)
            }
            control.step()?;
        }
        Ok(())
    })?;
    for (name, value) in &snapshot.opc.content_types.overrides {
        control.checkpoint()?;
        if name.starts_with('/') && equal(&name[1..], key, control)? {
            return Ok(Some(value));
        }
    }
    let extension = dot.map_or(key, |position| &key[position + 1..]);
    for (name, value) in &snapshot.opc.content_types.defaults {
        control.checkpoint()?;
        if name.len() == extension.len() {
            let same = control.scoped_stage(|control| -> Result<bool, ValueError> {
                control.begin_stage(name.len())?;
                for (a, b) in name.as_bytes().chunks(256).zip(extension.as_bytes().chunks(256)) {
                    let same = a.eq_ignore_ascii_case(b);
                    control.advance(a.len())?;
                    if !same {
                        return Ok(false);
                    }
                }
                Ok(true)
            })?;
            if same {
                return Ok(Some(value));
            }
        }
    }
    Ok(None)
}
fn check(snapshot: &XlsxSnapshot, subset: &str, control: &mut NativeEncodeControl<'_>) -> Result<Vec<Diagnostic>, ValueError> {
    let strict = subset == "strict";
    let (ns, rns, title, iso) = if strict {
        ("http://purl.oclc.org/ooxml/spreadsheetml/main", "http://purl.oclc.org/ooxml/officeDocument/relationships", "Strict", "ISO/IEC 29500-1")
    } else {
        ("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://schemas.openxmlformats.org/officeDocument/2006/relationships", "Transitional", "ISO/IEC 29500-4")
    };
    let mut output = Vec::new();
    let mut main = None;
    for expected in [OFFICE, OFFICE_STRICT] {
        for (owner, relationships) in snapshot.opc.relationships.groups() {
            control.checkpoint()?;
            if !owner.is_empty() {
                continue;
            }
            for relationship in relationships {
                control.checkpoint()?;
                if equal(&relationship.rel_type, expected, control)? {
                    main = Some(path("", &relationship.target, control)?);
                    break;
                }
            }
        }
        if main.is_some() {
            break;
        }
    }
    let mut root = None;
    if let Some(main) = main.as_deref() {
        for part in &snapshot.xml_parts {
            control.checkpoint()?;
            if equal(&part.path, main.trim_start_matches('/'), control)? {
                root = part.document.root.as_ref();
                break;
            }
        }
    }
    let Some(XmlNode::Element { name, attrs, .. }) = root else {
        diagnostic(&mut output, subset, "namespace-mismatch", Severity::Error, format_args!("xl/workbook.xml is missing or unparsable as XML -- cannot verify {iso} {title} conformance"), control)?;
        return Ok(output);
    };
    if name != "workbook" && !name.ends_with(":workbook") {
        diagnostic(&mut output, subset, "namespace-mismatch", Severity::Error, format_args!("xl/workbook.xml is missing or unparsable as XML -- cannot verify {iso} {title} conformance"), control)?;
        return Ok(output);
    }
    let conformance = attrs.iter().find(|attr| attr.name == "conformance").map(|attr| attr.value.as_str());
    let (mut main_namespace, mut relationship_namespaces, mut unbound) = (String::new(), Vec::<String>::new(), None::<String>);
    if let Some(root) = root {
        use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::{expanded_attribute_name, expanded_element_name, namespace_scope};
        let root_scope = namespace_scope(&[], root);
        match expanded_element_name(name, &root_scope) {
            Ok((namespace, _)) => main_namespace = namespace,
            Err(detail) => unbound = Some(detail),
        }
        let mut pending = vec![(root, root_scope)];
        while let Some((node, scope)) = pending.pop() {
            control.checkpoint()?;
            let XmlNode::Element { attrs, children, .. } = node else { continue };
            for attribute in attrs.iter().filter(|attribute| attribute.name.contains(':') && !attribute.name.starts_with("xmlns:")) {
                match expanded_attribute_name(&attribute.name, &scope) {
                    Ok((namespace, local)) if local == "id" && !relationship_namespaces.contains(&namespace) => relationship_namespaces.push(namespace),
                    Ok(_) => {}
                    Err(detail) => unbound = unbound.or(Some(detail)),
                }
            }
            pending.extend(children.iter().rev().map(|child| (child, namespace_scope(&scope, child))));
        }
    }
    if !equal(&main_namespace, ns, control)? {
        diagnostic(&mut output, subset, "namespace-mismatch", Severity::Error, format_args!("xl/workbook.xml root namespace is {main_namespace:?}, expected the {title} SpreadsheetML namespace {ns:?} ({iso})"), control)?;
    }
    for namespace in &relationship_namespaces {
        if !equal(namespace, rns, control)? {
            diagnostic(&mut output, subset, "relationships-namespace-mismatch", Severity::Error, format_args!("xl/workbook.xml relationship id attributes use the namespace {namespace:?}, expected the {title} officeDocument relationships namespace {rns:?}"), control)?;
        }
    }
    if let Some(detail) = unbound {
        diagnostic(&mut output, subset, "relationships-namespace-mismatch", Severity::Error, format_args!("xl/workbook.xml uses an undeclared namespace prefix: {detail}"), control)?;
    }
    if strict && conformance != Some("strict") {
        diagnostic(&mut output, subset, "conformance-attribute", Severity::Error, format_args!("xl/workbook.xml workbook@conformance is {conformance:?}, expected \"strict\" (ISO/IEC 29500-1 §12.3.24)"), control)?;
    }
    if !strict && conformance == Some("strict") {
        diagnostic(&mut output, subset, "conformance-attribute", Severity::Error, format_args!("xl/workbook.xml workbook@conformance is \"strict\" -- a document that declares Strict conformance cannot be honestly stamped Transitional"), control)?;
    }
    if strict {
        for (path, content_type) in snapshot.opc.parts.iter().map(|part| (&part.path, &part.content_type)).chain(snapshot.xml_parts.iter().map(|part| (&part.path, &part.content_type))) {
            control.checkpoint()?;
            if equal(content_type, VML, control)? {
                diagnostic(&mut output, subset, "vml-forbidden", Severity::Error, format_args!("part {path} declares legacy VML drawing content type {VML:?} -- ISO/IEC 29500-1 Strict removes VML support entirely"), control)?;
            }
        }
    }
    if let Some(main) = main {
        for (owner, relationships) in snapshot.opc.relationships.groups() {
            control.checkpoint()?;
            if !equal(owner, &main, control)? {
                continue;
            }
            for relationship in relationships {
                control.checkpoint()?;
                if equal(&relationship.rel_type, SHEET, control)? || equal(&relationship.rel_type, SHEET_STRICT, control)? {
                    let path = path(&main, &relationship.target, control)?;
                    let content_type = content_type(snapshot, &path, control)?;
                    if !matches!(content_type,Some(value)if equal(value,WORKSHEET,control)?) {
                        diagnostic(&mut output, subset, "worksheet-content-type-missing", Severity::Warning, format_args!("worksheet part {path} resolves content type {content_type:?}, expected {WORKSHEET:?} (ECMA-376 Part 1 §12.3.24)"), control)?;
                    }
                }
            }
        }
    }
    Ok(output)
}
pub fn validate(snapshot: &XlsxSnapshot, subset: &str, control: &mut SqliteSnapshotControl<'_>) -> store::io_schema::IoResult<()> {
    let limits = control.limits();
    let mut callback = |event: semio_framework_value::native_encoding::NativeEncodeProgress| control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot, event.completed, event.total).is_ok();
    let mut native = NativeEncodeControl::new(limits.max_value_bytes, &mut callback);
    let diagnostics = check(snapshot, subset, &mut native).map_err(store::io_schema::IoError::from_value_error)?;
    if diagnostics.iter().any(|diagnostic| matches!(diagnostic.severity, Severity::Error | Severity::Fatal)) {
        Err(store::io_schema::IoError { cause: ValueError::new(ValueRefusalKind::InvalidValue, "XLSX owned snapshot violates its exact profile").into(), diagnostics })
    } else {
        Ok(store::io_schema::IoOutcome { value: (), diagnostics })
    }
}

use semio_framework_value::{NativeEncodeControl, ValueError, ValueRefusalKind};

//! 🧮️ Composition of one registry out of the contributed manifests: each manifest is admitted on its own, a conflict keeps the extension that sorts first and every left-out part becomes a diagnostic. See [`super`].

use super::*;
use crate::extensions::schema::{FlowConversion, FlowExtensionContributes, FlowControl, FlowControlKind, FlowDiagnosticCode, FlowDisplay, FlowExtensionDiagnostic, FlowExtensionSurface, FlowTemplate, FlowTemplateRecord};
use neural::{ChannelSpec, OperatorInfo};
use std::collections::BTreeSet;

/// 📚️ What one composed registry knows beyond its operators and schemas.
#[derive(Default)]
pub(crate) struct FlowExtensionComposition {
    pub installed: std::sync::Arc<Vec<FlowExtensionInfo>>,
    pub surfaces: std::sync::Arc<Vec<FlowExtensionSurface>>,
    pub diagnostics: std::sync::Arc<Vec<FlowExtensionDiagnostic>>,
    pub conversions: BTreeMap<(String, String), String>,
    pub origins: BTreeMap<String, String>,
}

/// 🧾️ Who holds every identity admitted so far, in extension id order.
#[derive(Default)]
pub(crate) struct FlowAdmissionLedger {
    pub composition: FlowExtensionComposition,
    built_in: BTreeSet<String>,
    installed: Vec<FlowExtensionInfo>,
    surfaces: Vec<FlowExtensionSurface>,
    diagnostics: Vec<FlowExtensionDiagnostic>,
    schemas: BTreeMap<String, String>,
    templates: BTreeMap<String, String>,
    conversion_owners: BTreeMap<(String, String), String>,
}

impl FlowAdmissionLedger {
    /// 🚨️ Records one left-out contribution.
    pub fn refuse(&mut self, extension_id: &str, plugin_id: &str, code: FlowDiagnosticCode, member: &str, subject: &str, other: Option<&str>) {
        self.diagnostics.push(FlowExtensionDiagnostic::new(extension_id, plugin_id, code, member, subject, other));
    }

    /// 🔒️ Keeps the operators Flow itself registered out of reach of every manifest.
    pub fn reserve(&mut self, operators: impl Iterator<Item = String>) {
        self.built_in.extend(operators);
    }

    /// 🏁️ Seals the composition once every manifest has been offered.
    pub fn finish(mut self) -> FlowExtensionComposition {
        self.diagnostics.sort();
        self.composition.installed = std::sync::Arc::new(self.installed);
        self.composition.surfaces = std::sync::Arc::new(self.surfaces);
        self.composition.diagnostics = std::sync::Arc::new(self.diagnostics);
        self.composition
    }

    /// 📥️ Registers one decoded manifest, leaving out every member that cannot be admitted.
    pub fn admit(&mut self, registry: &mut neural::Registry, plugin_id: &str, manifest: FlowExtensionManifest) {
        let FlowExtensionManifest { id, name, version, contributes, .. } = manifest;
        if !is_version(&version) {
            self.refuse(&id, plugin_id, FlowDiagnosticCode::InvalidVersion, "version", &version, None);
            let FlowExtensionContributes { schemas, operators, templates, .. } = contributes;
            schemas.retire_cold();
            operators.retire_cold();
            templates.into_iter().for_each(|template| template.tree.retire_cold());
            return;
        }
        let mut surface = FlowExtensionSurface { id: id.clone(), plugin_id: plugin_id.into(), name: name.clone(), version: version.clone(), translations: contributes.translations, ..Default::default() };
        for schema in contributes.schemas {
            match self.schemas.get(&schema.id) {
                Some(owner) => {
                    if registry.schema(&schema.id) != Some(&schema) {
                        let owner = owner.clone();
                        self.refuse(&id, plugin_id, FlowDiagnosticCode::DuplicateSchema, "schemas", &schema.id, Some(&owner));
                    }
                    schema.retire_cold();
                }
                None => {
                    self.schemas.insert(schema.id.clone(), id.clone());
                    if registry.schema(&schema.id).is_none() {
                        registry.register_schema(schema);
                    } else {
                        schema.retire_cold();
                    }
                }
            }
        }
        for info in contributes.operators {
            if self.built_in.contains(&info.id) {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::DuplicateOperator, "operators", &info.id, Some("flow"));
                info.retire_cold();
                continue;
            }
            if let Some(owner) = self.composition.origins.get(&info.id).cloned() {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::DuplicateOperator, "operators", &info.id, Some(&owner));
                info.retire_cold();
                continue;
            }
            self.composition.origins.insert(info.id.clone(), id.clone());
            surface.operators.push(info.id.clone());
            if registry.operator_info(&info.id).is_some() {
                info.retire_cold();
                continue;
            }
            let operator_id = info.id.clone();
            registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator: Box::new(ContributedExtensionStub { metadata: Some(semio_framework_value_ordered::ordered::SharedOwner::from_cold(neural::PendingOperatorMetadata { extension_id: plugin_id.to_string(), operator_id })), retirement: semio_framework_value::retirement::controlled::RetainedOwnerGate::new(None) }) }], &[]);
        }
        for conversion in contributes.conversions {
            let subject = format!("{} → {}", conversion.from, conversion.to);
            let pair = (conversion.from.clone(), conversion.to.clone());
            if !surface.operators.contains(&conversion.operator) {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::UnknownOperator, "conversions", &conversion.operator, None);
            } else if !registry.operator_info(&conversion.operator).is_some_and(|info| converts(info, &conversion)) {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::InvalidConversion, "conversions", &subject, Some(&conversion.operator));
            } else if let Some(owner) = self.conversion_owners.get(&pair).cloned() {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::DuplicateConversion, "conversions", &subject, Some(&owner));
            } else {
                self.conversion_owners.insert(pair.clone(), id.clone());
                self.composition.conversions.insert(pair, conversion.operator.clone());
                surface.conversions.push(conversion);
            }
        }
        for control in contributes.controls {
            match self.check_control(registry, &surface, &control) {
                Ok(()) => surface.controls.push(control),
                Err((code, subject)) => self.refuse(&id, plugin_id, code, "controls", &subject, None),
            }
        }
        for display in contributes.displays {
            match check_display(registry, &surface, &display) {
                Ok(()) => surface.displays.push(display),
                Err((code, subject)) => self.refuse(&id, plugin_id, code, "displays", &subject, None),
            }
        }
        for FlowTemplate { id: template_id, tree } in contributes.templates {
            if template_id.is_empty() || tree.neurons.is_empty() {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::InvalidTemplate, "templates", &template_id, None);
            } else if let Some(wire) = dangling_wire(&tree) {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::DanglingWire, "templates", &template_id, Some(&wire));
            } else if let Some(owner) = self.templates.get(&template_id).cloned() {
                self.refuse(&id, plugin_id, FlowDiagnosticCode::DuplicateTemplate, "templates", &template_id, Some(&owner));
            } else {
                self.templates.insert(template_id.clone(), id.clone());
                surface.templates.push(FlowTemplateRecord { id: template_id, tree_json: semio_framework_pack_json::to_json_string(&tree) });
            }
            tree.retire_cold();
        }
        self.installed.push(FlowExtensionInfo { id, name, version, plugin_id: Some(plugin_id.into()) });
        self.surfaces.push(surface);
    }

    fn check_control(&self, registry: &neural::Registry, surface: &FlowExtensionSurface, control: &FlowControl) -> Result<(), (FlowDiagnosticCode, String)> {
        let info = own_operator(registry, surface, &control.operator)?;
        if !declares(&info.inputs, &control.channel) && info.variadic_input.as_ref().is_none_or(|variadic| variadic.slot_key != control.channel) {
            return Err((FlowDiagnosticCode::UnknownChannel, format!("{}.{}", control.operator, control.channel)));
        }
        let finite = [control.min, control.max, control.step].into_iter().flatten().all(f64::is_finite);
        let ordered = control.min.zip(control.max).is_none_or(|(min, max)| min < max) && control.step.is_none_or(|step| step > 0.0);
        let complete = match control.kind {
            FlowControlKind::Slider => control.min.is_some() && control.max.is_some(),
            FlowControlKind::Choice => !control.choices.is_empty(),
            _ => true,
        };
        if finite && ordered && complete { Ok(()) } else { Err((FlowDiagnosticCode::InvalidControl, format!("{}.{}", control.operator, control.channel))) }
    }
}

fn own_operator<'r>(registry: &'r neural::Registry, surface: &FlowExtensionSurface, operator: &String) -> Result<&'r OperatorInfo, (FlowDiagnosticCode, String)> {
    registry.operator_info(operator).filter(|_| surface.operators.contains(operator)).ok_or_else(|| (FlowDiagnosticCode::UnknownOperator, operator.clone()))
}

fn declares(channels: &[ChannelSpec], name: &str) -> bool {
    channels.iter().any(|channel| channel.name == name)
}

/// 🔢️ Whether `version` is one to three dot-separated numbers with an optional `-label`.
fn is_version(version: &str) -> bool {
    let (numbers, label) = version.split_once('-').map_or((version, None), |(numbers, label)| (numbers, Some(label)));
    let parts: Vec<&str> = numbers.split('.').collect();
    parts.len() <= 3 && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())) && label.is_none_or(|label| !label.is_empty() && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-'))
}

/// 🔀️ Whether the operator's first input takes `from` and its first output gives `to`.
fn converts(info: &OperatorInfo, conversion: &FlowConversion) -> bool {
    let carries = |channel: Option<&ChannelSpec>, value_type: &String| channel.is_some_and(|channel| channel.value_types.is_empty() || channel.value_types.iter().any(|held| held == value_type));
    carries(info.inputs.first(), &conversion.from) && carries(info.outputs.first(), &conversion.to)
}

/// 🪢️ The first wire of a template, or of a cluster inside it, that names a node its own tree lacks.
fn dangling_wire(tree: &neural::Tree) -> Option<String> {
    let held: BTreeSet<&str> = tree.neurons.iter().map(|neuron| neuron.id.as_str()).collect();
    let own = tree.synapses.iter().find(|wire| !held.contains(wire.from.as_str()) || !held.contains(wire.to.as_str())).map(|wire| wire.id.clone());
    own.or_else(|| tree.neurons.iter().filter_map(|neuron| neuron.tree.as_deref()).find_map(dangling_wire))
}

fn check_display(registry: &neural::Registry, surface: &FlowExtensionSurface, display: &FlowDisplay) -> Result<(), (FlowDiagnosticCode, String)> {
    match (&display.operator, &display.channel, &display.value_type) {
        (Some(operator), Some(channel), None) => {
            let info = own_operator(registry, surface, operator)?;
            if declares(&info.outputs, channel) { Ok(()) } else { Err((FlowDiagnosticCode::UnknownChannel, format!("{operator}.{channel}"))) }
        }
        (None, None, Some(value_type)) if !value_type.is_empty() => Ok(()),
        _ => Err((FlowDiagnosticCode::InvalidDisplay, format!("{:?}", display.kind))),
    }
}

/// 🔁️ Operator ids added, removed or re-declared between two compositions, given the extensions whose contribution changed.
pub(crate) fn changed_operators(changed: &BTreeSet<&String>, before: &FlowExtensionComposition, after: &FlowExtensionComposition) -> BTreeSet<String> {
    before.origins.iter().chain(after.origins.iter()).filter(|(_, extension)| changed.contains(extension)).map(|(operator, _)| operator.clone()).collect()
}

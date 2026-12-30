//! 🧱️ Builds a funded retained form for validated IFC beam geometry.
use super::beam_resize::BeamResizeAdmission;
use super::beam_resize_body::{changed_values, draft_values, BeamDimensionInput, BeamResizeBodySource};
use super::beam_resize_stage_input::BeamResizeStageInput;
use super::beam_resize_preview::PreviewOutcome;
use semio_framework_job::{admit_original_construction_settled, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue, Number, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::action_staging::{StagedFormRequest, StagedFormStatus, StagedFormToken};
use semio_ui_locale::Locale;
use std::{fmt, mem::size_of};

const KEYS: [&str; 6] = ["entityId", "expectedRevision", "instanceId", "length", "width", "height"];

pub(super) fn build(
    request: &StagedFormRequest, input: &BeamResizeStageInput<'_>, geometry: BeamResizeAdmission, preview: PreviewOutcome,
    admission: &mut OriginalConstructionAdmission, output: &mut Option<BeamResizeBodySource>,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    let current = [geometry.length, geometry.width, geometry.height];
    let demand = construction_demand(&request.token);
    admit_original_construction_settled(cx, admission, output, demand, 1, |_, _| {
        crate::details::costed((|| {
            let interpreted = draft_values(&std::array::from_fn(|index| (input.fields[index], current[index])), request.locale)?;
            let commit = if matches!(preview, PreviewOutcome::Verified(_)) { changed_values(interpreted, current) } else { None };
            construct(request, input, current, interpreted, commit, matches!(preview, PreviewOutcome::Invalid), demand)
        })())
    })
}

pub(super) fn construction_demand(token: &StagedFormToken) -> OriginalConstructionDemand {
    let token_bytes = token.action.len() + token.generation.len() + token.revision.len() + token.window.len();
    let controls = 3 * (size_of::<BeamDimensionInput>() + 64);
    let args = 6 * size_of::<(String, DslValue)>() + 160;
    let capacity = 4 * token_bytes + controls + args + 2;
    OriginalConstructionDemand {
        items: 1, copy_bytes: size_of::<BeamResizeBodySource>() + capacity,
        capacity_bytes: capacity, release_bytes: 0, depth: 3,
    }
}

fn construct(
    request: &StagedFormRequest, input: &BeamResizeStageInput<'_>, current: [f64; 3],
    interpreted: [Option<f64>; 3], commit: Option<[DslValue; 3]>, geometry_error: bool, demand: OriginalConstructionDemand,
) -> Result<(BeamResizeBodySource, RetainedCloneProgress), ValueError> {
    let mut capacity = 0;
    let mut controls = Vec::new();
    reserve(&mut controls, 3, &mut capacity)?;
    for (field, entry) in input.fields.iter().enumerate() {
        let text = if let DslValue::String(text) = entry {
            copy(text, &mut capacity)?
        } else {
            let number = match entry {
                DslValue::Null => current[field],
                DslValue::Number(number) => number.as_f64(),
                _ => return Err(invalid()),
            };
            let text = Text::dimension(number, request.locale)?;
            copy(text.as_str()?, &mut capacity)?
        };
        controls.push(BeamDimensionInput {
            token: copy_token(&request.token, &mut capacity)?, field, text,
            valid: interpreted[field].is_some(),
        });
    }

    let commit_args = if let Some([length, width, height]) = commit {
        let mut fields = Vec::new();
        reserve(&mut fields, KEYS.len(), &mut capacity)?;
        let entity = Text::formatted(format_args!("{}", input.query.entity_id))?;
        let authority = [
            DslValue::String(copy(entity.as_str()?, &mut capacity)?),
            DslValue::String(copy(&request.token.revision, &mut capacity)?),
            DslValue::Number(Number::Int(i64::from(input.query.instance_id))),
        ];
        for (key, value) in KEYS.iter().zip(authority.into_iter().chain([length, width, height])) {
            fields.push((copy(key, &mut capacity)?, value));
        }
        Some(DslValue::Object(fields))
    } else {
        None
    };

    let status = StagedFormStatus {
        token: copy_token(&request.token, &mut capacity)?, ready: commit_args.is_some(), commit_args,
        diagnostics: Vec::new(), diagnostic_offset: copy("0", &mut capacity)?, diagnostic_total: copy("0", &mut capacity)?,
    };
    let body = BeamResizeBodySource { status, locale: request.locale, inputs: controls, geometry_error };
    Ok((body, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() }))
}

fn copy_token(token: &StagedFormToken, capacity: &mut usize) -> Result<StagedFormToken, ValueError> {
    Ok(StagedFormToken {
        action: copy(&token.action, capacity)?, generation: copy(&token.generation, capacity)?,
        revision: copy(&token.revision, capacity)?, window: copy(&token.window, capacity)?,
    })
}

fn copy(text: &str, capacity: &mut usize) -> Result<String, ValueError> {
    let mut output = String::new();
    output.try_reserve_exact(text.len()).map_err(|_| allocation())?;
    output.push_str(text);
    *capacity += output.capacity();
    Ok(output)
}

fn reserve<T>(output: &mut Vec<T>, count: usize, capacity: &mut usize) -> Result<(), ValueError> {
    output.try_reserve_exact(count).map_err(|_| allocation())?;
    *capacity += output.capacity() * size_of::<T>();
    Ok(())
}

struct Text { bytes: [u8; 64], len: usize }

impl Text {
    fn formatted(args: fmt::Arguments<'_>) -> Result<Self, ValueError> {
        use fmt::Write;
        let mut text = Self { bytes: [0; 64], len: 0 };
        text.write_fmt(args).map_err(|_| invalid())?;
        Ok(text)
    }
    fn dimension(number: f64, locale: Locale) -> Result<Self, ValueError> {
        let mut text = if (1e-6..1e8).contains(&number) {
            Self::formatted(format_args!("{number}"))
        } else {
            Self::formatted(format_args!("{number:e}"))
        }?;
        if locale == Locale::De {
            for byte in &mut text.bytes[..text.len] {
                if *byte == b'.' { *byte = b','; }
            }
        }
        Ok(text)
    }
    fn as_str(&self) -> Result<&str, ValueError> {
        std::str::from_utf8(&self.bytes[..self.len]).map_err(|_| invalid())
    }
}

impl fmt::Write for Text {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end = self.len + value.len();
        self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?.copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "beam.stage-body-construction") }
fn allocation() -> ValueError { ValueError::literal(ValueRefusalKind::AllocationFailed, "beam.stage-body-allocation") }

//! 📨️ Validate and persist one response from the addressed answering window.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, RequestId};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::answering::Delivery;
use crate::editor::forms::modes::blueprint::windows::try_wizard::{changes, config::FormsTryWindowConfig, delivery, failing_pages, settled, stored, transient::FormsTryWindowTransient};
use std::collections::BTreeSet;
use std::sync::Mutex;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "submit")]
pub struct Submit {
    pub window_id: String,
    pub window_kind_id: String,
    /// 🔁️ Sends a response again that was submitted but never became visible, under the same identity.
    pub retry: Option<bool>,
}

pub fn handle(_payload: &Submit, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(Fault::from("forms-submit-window-context-required"))
}

/// 🔢️ Questions one turn loads or checks, so that a long form reports progress and stays cancellable.
pub const SUBMIT_QUESTIONS_PER_TURN: usize = 50;

/// 🔒️ Windows with a submission still running; its answers are not yet visible to a second one.
static RUNNING: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());

/// 🔒️ Held by one running submission and released when it is dropped.
struct Claim((String, String));

impl Drop for Claim {
    fn drop(&mut self) {
        RUNNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&self.0);
    }
}

/// 📨️ One submission in progress: first the answers are loaded page by page, then checked and collected page by page.
#[derive(Default)]
pub struct SubmitWork {
    values: crate::playbook::PlaybookValues,
    answers: Vec<crate::schema::response::FormsAnswer>,
    loaded: usize,
    checked: usize,
    claim: Option<Claim>,
}

pub type Submitted = (Emit<FormMutation, FormsConfigMutation>, FormsTryWindowConfig);

impl SubmitWork {
    /// 🔢️ The most turns one submission of `spec` takes.
    pub fn work_items(spec: &FormsSnapshot) -> usize {
        spec.definition.steps.len() * 2 + 2
    }

    /// 🔒️ Whether this submission may run: `false` while another one of the same window is still running.
    pub fn claim(&mut self, app_instance_id: &str, window_id: &str) -> bool {
        if self.claim.is_some() { return true; }
        let key = (app_instance_id.to_string(), window_id.to_string());
        if !RUNNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(key.clone()) { return false; }
        self.claim = Some(Claim(key));
        true
    }

    /// 👣️ One turn; `None` asks for the next one.
    pub fn advance(&mut self, spec: &FormsSnapshot, config: &FormsTryWindowConfig, transient: &FormsTryWindowTransient, definition_version: &str, retry: bool, offered: &[String]) -> Result<Option<Submitted>, Fault> {
        let unchanged = || Ok(Some((Emit::default(), config.clone())));
        let pending = match delivery(spec, config) {
            Delivery::Unsent => None,
            Delivery::InFlight if retry => config.submitted_response_id.as_ref(),
            Delivery::Arrived => return Ok(Some((Emit::default(), settled(config)))),
            Delivery::InFlight | Delivery::Delivered => return unchanged(),
        };
        let definition = &spec.definition;
        if definition.steps.is_empty() { return Err(Fault::from("forms-submit-empty-form")); }
        let settings = definition.settings.as_ref();
        if settings.and_then(|settings| settings.closed) == Some(true) || settings.and_then(|settings| settings.response_limit).is_some_and(|limit| spec.responses.len() >= limit as usize) { return unchanged(); }
        let now = dsl::os_identity::unix_millis();
        if crate::schema::definition::schedule(settings, now) != crate::schema::definition::FormsSchedule::Open { return unchanged(); }
        if definition.welcome.is_some() && !config.started { return unchanged(); }
        let mut budget = 0;
        if self.loaded < definition.steps.len() {
            if self.loaded == 0 && !changes(definition, config).is_empty() { return Ok(Some((Emit::default(), FormsTryWindowConfig { attempted: true, refusals: config.refusals.wrapping_add(1), ..config.clone() }))); }
            let stored = stored(definition, config, transient);
            while self.loaded < definition.steps.len() && budget < SUBMIT_QUESTIONS_PER_TURN {
                let step = &definition.steps[self.loaded];
                for question in &step.blocks {
                    let value = stored(&question.id).unwrap_or_else(|| crate::answering::initial_answer(question));
                    crate::answering::insert_answer(&mut self.values, question, &value);
                }
                budget += step.blocks.len().max(1);
                self.loaded += 1;
            }
            return Ok(None);
        }
        while self.checked < definition.steps.len() && budget < SUBMIT_QUESTIONS_PER_TURN {
            let index = self.checked;
            let step = &definition.steps[index];
            crate::answering::drop_hidden(definition, step, &mut self.values);
            if !crate::answering::failures(step, &self.values, offered).is_empty() {
                let page = failing_pages(definition, index, &stored(definition, config, transient), offered, crate::editor::forms::modes::blueprint::windows::try_wizard::question_seed(definition, config)).iter().position(|failed| *failed).unwrap_or(0) as u32;
                return Ok(Some((Emit::default(), FormsTryWindowConfig { current_step_index: index as u32, current_page: page, started: true, reviewing: false, attempted: true, refusals: config.refusals.wrapping_add(1), ..config.clone() })));
            }
            for question in crate::answering::visible_questions(step, &self.values) {
                if matches!(question.kind.as_str(), "note" | "image") { continue; }
                self.answers.push(crate::schema::response::FormsAnswer { question_id: question.id.clone(), label: question.label.clone(), kind: question.kind.clone(), value: self.values.get(&question.id).filter(|_| crate::schema::validation::is_askable(&question.kind, offered)).cloned().unwrap_or(semio_framework_value::DslValue::Null) });
            }
            budget += step.blocks.len().max(1);
            self.checked += 1;
        }
        if self.checked < definition.steps.len() { return Ok(None); }
        let id = pending.cloned().unwrap_or_else(|| crate::schema::create_form_id("response"));
        let response = crate::schema::response::FormsResponse { id, submitted_at: now, definition_version: definition_version.to_string(), answers: std::mem::take(&mut self.answers) };
        let next = FormsTryWindowConfig { submitted_response_id: Some(response.id.clone()), attempted: false, ..config.clone() };
        let mutation = FormMutation::CommitResponse(crate::mutations::commit_response::mutation::CommitResponse { response, index: None, restore: None });
        Ok(Some((Emit { artifact_mutations: vec![mutation], ..Default::default() }, next)))
    }

    /// 🧹️ Releases the loaded answers of a finished or cancelled submission.
    pub fn retire(self) {
        self.values.retire_cold();
    }
}

/// 📬️ Runs the submission once more after the response was committed, which drops the local answers.
pub fn settle_effect(payload: &Submit) -> Effect {
    let again = Submit { retry: None, ..payload.clone() };
    Effect::DispatchAction { req: RequestId(0x666f_7273), action: "submit".into(), args: Some(semio_framework_value::ToValue::to_value(&again)), delay_ms: 0 }
}

/// 📨️ A whole submission at once, for callers that do not report progress.
pub fn handle_window(spec: &FormsSnapshot, config: &FormsTryWindowConfig, transient: &FormsTryWindowTransient, definition_version: String, retry: bool, offered: &[String]) -> Result<Submitted, Fault> {
    let mut work = SubmitWork::default();
    loop {
        if let Some(submitted) = work.advance(spec, config, transient, &definition_version, retry, offered)? {
            work.retire();
            return Ok(submitted);
        }
    }
}

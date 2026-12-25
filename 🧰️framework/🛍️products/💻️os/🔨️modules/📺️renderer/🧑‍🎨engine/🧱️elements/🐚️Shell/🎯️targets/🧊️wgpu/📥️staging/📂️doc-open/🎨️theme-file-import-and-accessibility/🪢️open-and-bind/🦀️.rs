//! 🪢️ A binding Open File gesture of the native shell: the hidden `bindAction` and `extensions` arguments keep the picked
//! file open and answer the asking program with the address of the kept artifact.

/// 🧾️ What a binding gesture runs afterwards and which files it offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NaturalBind {
    pub action: String,
    pub extensions: Vec<String>,
}

/// 🏁️ How a binding gesture ends once the file is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NaturalBindAnswer {
    Dispatch { action: String, value: String },
    SessionGone,
}

impl NaturalBind {
    /// 🚪️ Both arguments, or a plain open.
    pub fn from_args(action: Option<&str>, extensions: Option<&str>) -> Option<Self> {
        let action = action.filter(|action| !action.is_empty())?;
        let extensions: Vec<String> = extensions?.split(',').map(|extension| extension.trim().to_lowercase()).filter(|extension| extension.len() > 1 && extension.starts_with('.')).collect();
        (!extensions.is_empty()).then(|| Self { action: action.to_string(), extensions })
    }

    pub fn accept(&self) -> String {
        self.extensions.join(",")
    }

    pub fn accepts(&self, file_name: &str) -> bool {
        let file_name = file_name.to_lowercase();
        self.extensions.iter().any(|extension| file_name.ends_with(extension.as_str()))
    }

    pub fn answer(&self, document_id: &str, coordinate: &str, invoking_alive: bool) -> NaturalBindAnswer {
        if !invoking_alive {
            return NaturalBindAnswer::SessionGone;
        }
        NaturalBindAnswer::Dispatch { action: self.action.clone(), value: format!("{document_id}!{coordinate}") }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

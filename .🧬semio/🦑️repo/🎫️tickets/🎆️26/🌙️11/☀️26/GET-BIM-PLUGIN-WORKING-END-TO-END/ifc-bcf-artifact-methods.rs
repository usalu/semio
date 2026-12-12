    /// 💬️ Writes selections against identities emitted into this artifact.
    pub fn export_bcf(&self, model: &ModelSnapshot) -> Result<Vec<u8>, String> {
        use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf;
        let _ = self.resolver()?;
        let mut document = bcf::document_of(model);
        for ((_, issue), topic) in model.issues.iter().zip(document.topics.iter_mut()) {
            let lookup = |id: &String| self.authored_guids.get(id).cloned().ok_or_else(|| format!("IFC export omitted selected product: {id}"));
            let selection = issue.elements.iter().map(&lookup).collect::<Result<Vec<_>, _>>()?;
            let isolate = issue.viewpoint.iter().flat_map(|viewpoint| viewpoint.isolate.iter()).map(&lookup).collect::<Result<Vec<_>, _>>()?;
            if let Some(viewpoint) = topic.viewpoints.first_mut() {
                viewpoint.selection = selection;
                viewpoint.exceptions = isolate;
            }
        }
        bcf::write_document(&document)
    }

    fn resolver(&self) -> Result<impl Fn(&str) -> Option<String>, String> {
        let mut by_guid = BTreeMap::new();
        for (id, guid) in &self.authored_guids {
            if by_guid.insert(guid.clone(), id.clone()).is_some() {
                return Err(format!("duplicate emitted IFC GlobalId: {guid}"));
            }
        }
        Ok(move |guid: &str| by_guid.get(guid).cloned())
    }

    /// 📥️ Resolves BCF references against this artifact's emitted identities.
    pub fn import_bcf(&self, bytes: &[u8]) -> Result<semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::ImportedIssues, String> {
        let resolve = self.resolver()?;
        semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::import_bcf(bytes, &resolve)
    }

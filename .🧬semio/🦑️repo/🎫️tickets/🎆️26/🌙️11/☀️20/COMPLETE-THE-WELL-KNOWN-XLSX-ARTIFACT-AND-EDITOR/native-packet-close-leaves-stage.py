from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
live = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b") / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base" / "📋️native"
stage = root / "🗑️generated" / "ingress-payload-close"
entries = []

def insert(source, target, needle, body):
    actual = source.read_bytes()
    text = actual.decode()
    assert text.count(needle) == 1
    candidate = text.replace(needle, body + needle).encode()
    (stage / target).write_bytes(candidate)
    entries.append({"file": target, "preimage": hashlib.sha256(actual).hexdigest(),
                    "candidate": hashlib.sha256(candidate).hexdigest()})

insert(live / "pack-alias.rs", "pack-alias.rs", "    /// 🪢 Advances a counted alias return under the original packet fragment.", """    /// 📏️ Quotes the counted alias return while its retaining fragment remains borrowed.
    pub fn close_retained_root_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing {
            match self.owner.as_ref() {
                Some(owner) if !owner.terminal_is_empty() => return owner.close_retained_root_quote(),
                None => return Ok((RetirementDemand::default(), 0)),
                Some(_) => {},
            }
        }
        let bytes = if self.closing { size_of::<Option<RetainedIndexedFieldOwner<DslValue>>>() } else { size_of::<bool>() };
        Ok((RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1))
    }

""")

insert(live / "fragment.rs", "fragment.rs", "    pub(super) fn close(&mut self, scan:", """    /// 📏️ Quotes the fragment's retained alias return or its empty wrapper.
    pub(super) fn close_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        match self.owner.as_ref() {
            Some(owner) if !owner.terminal_is_empty() => owner.close_retained_root_quote(),
            Some(_) => Ok((RetirementDemand {
                copy_bytes: size_of::<Option<semio_framework_value::retained_clone::RetainedIndexedFieldOwner<DslValue>>>(),
                depth: 1, ..Default::default()
            }, 1)),
            None => Ok((RetirementDemand::default(), 0)),
        }
    }

""")

insert(live / "raw.rs", "raw.rs", " pub fn close(original:", """ /// 📏️ Quotes the exact next JSON driver or retained packet close under the original fragment.
 pub(super) fn close_quote(&self) -> Result<Option<(RetirementDemand, u64, usize)>, ValueError> {
  let slot = |copy_bytes| RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
  if self.phase == Phase::Closing && self.header_span.is_none() && self.driver.is_none() && self.octets.is_none() {
   if let Some(alias) = self.alias.as_ref() {
    return if alias.terminal_is_empty() {
     Ok(Some((slot(size_of::<Option<PackAlias>>()), 1, 1)))
    } else {
     let (demand, work) = alias.close_retained_root_quote()?;
     Ok(Some((demand, work, 1)))
    };
   }
  }
  let (demand, work, items) = if self.phase != Phase::Closing {
   (phase_demand(), 1, 1)
  } else if self.header_span.is_some() {
   (header_demand(), 1, 1)
  } else if let Some(driver) = self.driver.as_ref() {
   let Some(quote) = driver.numeric_close_quote()? else { return Ok(None); };
   quote
  } else if self.octets.is_some() {
   (slot(size_of::<Option<ClipboardOctetReader>>()), 1, 1)
  } else if self.fields.is_some() {
   (slot(size_of::<Option<ClipboardFieldReader>>()), 1, 1)
  } else {
   (Self::birth_demand(), 1, 1)
  };
  Ok(Some((add_demand(demand, slot(0))?, work.checked_add(1).ok_or_else(invalid)?, items)))
 }

""")

(stage / "packet-leaves.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)

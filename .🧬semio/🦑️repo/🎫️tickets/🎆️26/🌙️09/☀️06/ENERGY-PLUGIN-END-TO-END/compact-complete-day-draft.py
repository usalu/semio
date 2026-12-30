"""🧩 Produce a detached patch against the current schedule identity owner."""
from pathlib import Path
from difflib import unified_diff
ROOT = Path(__file__).parent
REL = '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🗓️schedules/🦀️.rs'
old = Path(REL).read_text()
helper = '''fn complete_compact_days(items: &[Value]) -> bool {
    let (mut period, mut selected, mut last, mut pending) = (false, false, 0usize, None);
    for item in items {
        let Some(entry) = row_text(item) else { return false };
        if let Some(end) = pending.take() {
            if entry.parse::<f64>().ok().is_none_or(|value| !value.is_finite()) { return false; }
            last = end;
        } else if after(&entry, "Through").is_some() {
            if period && (!selected || last != 1440) { return false; }
            (period, selected, last) = (true, false, 0);
        } else if let Some(days) = after(&entry, "For") {
            if !period || days.is_empty() || (selected && last != 1440) { return false; }
            (selected, last) = (true, 0);
        } else if after(&entry, "Interpolate").is_some() {
            if !selected || last != 0 { return false; }
        } else if let Some(time) = after(&entry, "Until") {
            if !selected { return false; }
            let mut parts = time.split(':');
            let (Some(hour), Some(minute), None) = (parts.next(), parts.next(), parts.next()) else { return false };
            let (Ok(hour), Ok(minute)) = (hour.trim().parse::<usize>(), minute.trim().parse::<usize>()) else { return false };
            if hour > 24 || minute > 59 || (hour == 24 && minute != 0) { return false; }
            let end = hour * 60 + minute;
            if end <= last { return false; }
            pending = Some(end);
        } else { return false; }
    }
    period && selected && last == 1440 && pending.is_none()
}

'''
anchor='/// 📅️ Decodes every schedule of the document into the model and returns their names.\n'
assert old.count(anchor)==1
new=old.replace(anchor,helper+anchor)
a='    let compacts: Vec<_> = compacts.iter().copied().filter(|(name, _)| !ambiguous(name)).collect();\n'
b='''    let compacts: Vec<_> = compacts.iter().copied().filter(|(name, _)| !ambiguous(name)).filter(|(name, fields)| {
        let items = fields.get("data").and_then(Value::as_array).map_or::<&[Value], _>(&[], Vec::as_slice);
        if complete_compact_days(items) { true } else {
            notices.push(notice("epjson.schedule.incomplete-day", "Schedule:Compact", name, "The schedule has an incomplete or invalid daily interval and is skipped.", "Der Zeitplan hat ein unvollständiges oder ungültiges Tagesintervall und wird übersprungen."));
            false
        }
    }).collect();
'''
assert new.count(a)==1
new=new.replace(a,b)
(ROOT/'compact-complete-day-draft.patch').write_text(''.join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+REL,tofile='b/'+REL)))
print('PASS patch anchors on current identity source')
